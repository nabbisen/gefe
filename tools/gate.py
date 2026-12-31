#!/usr/bin/env python3
"""Every gate of gefe, each as a subcommand that CI and a developer both call.

    python3 tools/gate.py GATE [--ci] [--offline]

    fmt       formatting of the workspace
    lint      lints, with every warning as an error
    test      every test, in a debug and in a release build; --fresh for fresh seeds
    nostd     the four crates, built for a target without the standard library
    msrv      the build and the tests with the minimum Rust version
    rules     the self-tests of the scripts, and then the checks of tools/checks/
    deny      advisories, licenses, sources and bans
    docs      the documentation: its tools, its generated pages, the book, the API
    stress    each stress run by itself, through the guard
    miri      the tests of the four crates and of gefe, and the pinned runs, under
              the interpreter, for a big-endian and a 32-bit target, each test in a
              process of its own; with --target=TARGET, for that one; with --ci, a
              time above its mark fails
    latest    the tests with the newest stable compiler that is installed (a notice)
    prepush   the gate before a push
    mutants   mutation testing of the four crates and of gefe, through the guard
    bench     the benchmark programs, through the guard
    versions  prints what tools/versions holds; with a name, that one value

What holds for every gate, so that it shows the same thing wherever it runs:

- The compiler and the tools are those of tools/versions. With another, the
  gate says so before it runs anything and ends with a status that is not 0.
- The lock file decides: every call of cargo that reads it is made with --locked.
- The caller's environment does not reach a gate. A fixed list of variables is
  passed on, and nothing else, also to git. Flags for the compiler, a wrapper
  for it and the folders of the build are set here, so that a configuration
  file of Cargo outside the repository does not set them. Where such a file
  sets anything else that could change what is built or run, no gate runs.
- The last line names the gate, the result, the commit and the compiler.

--ci       for a machine that runs nothing else: all cores, and no guard
--offline  nothing is fetched: no crate, and no list of advisories

Standard library only, from Python 3.11 on.
"""
import argparse
import concurrent.futures
import datetime
import json
import os
import pathlib
import platform
import re
import shlex
import shutil
import stat
import subprocess
import sys
import threading
import time

if sys.version_info < (3, 11):
    sys.exit("gate: Python 3.11 or later is needed, and this is %s" % platform.python_version())

sys.dont_write_bytecode = True
# Nothing is read from the folders in which Python keeps compiled files beside
# the sources. Such a folder is ignored, so the gate before a push does not
# compare it, and a compiled file there can be made to be read in the place of
# a changed source. Python looks for compiled files below this place instead.
# It is below a file of the commit, and below a file there is no folder. This
# stands before the first module of gefe is read, and the gate ends here where
# that file is none.
NO_COMPILED_FILES = pathlib.PurePath("tools", "versions", "no-compiled-files")
if not (pathlib.Path(__file__).resolve().parent / "versions").is_file():
    sys.exit("gate: tools/versions is no file, and the gate reads the versions of its tools from it")
sys.pycache_prefix = str(pathlib.Path(__file__).resolve().parent.parent / NO_COMPILED_FILES)
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import tomllib  # noqa: E402

import child  # noqa: E402
import heavy  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parent.parent

# The crates of the core layer that exist (ADR-0002). `nostd` runs on exactly
# these, and fails when one is missing. The gate before a push plans it where one
# of them changed, and `miri` runs the examples of their documentation.
CORE_CRATES = ("gefe-math", "gefe-core", "gefe-engine", "gefe-ga")
# The crates whose tests `miri` runs and that `mutants` mutates: those of the core
# layer, and `gefe`, the first of the run layer. Each of the two gates fails when
# one is missing.
CHECKED_CRATES = (*CORE_CRATES, "gefe")

# What cargo-mutants writes and says. Its lists name each mutant of a run once, by its outcome.
# It ends with 2 where a mutant was missed, and with 3 where one ran out of time.
MUTANT_LISTS = ("caught", "missed", "timeout", "unviable")
MUTANTS_MISSED = 2
MUTANTS_OUT_OF_TIME = 3
# A mutant that ran out of time while the guard paused the run is judged again, at most so often.
JUDGED_AGAIN = 3
# Where the tool builds: a folder that no other gate builds in, and that is emptied before each
# call of the tool. The tool builds its copy of the tree, with a mutant in it. In the folder of
# the other gates Cargo took such a build for the build of the working copy, whose sources are
# older, and the next gate tested a mutant (RFC 001, "Testing and verification").
MUTANTS_BUILD = pathlib.PurePosixPath("target/mutants-build")
# A source tells the tool to make no mutant of a function with the path `mutants::skip` in an
# attribute, also inside `cfg_attr`, and also with blanks or a comment between the parts of the
# path. The tool reads it as text, so it needs no crate of that name. The gate refuses the first
# word of the path wherever it stands in a source that the tool mutates.
MUTANTS_WORD = re.compile(r"\bmutants\b")
# What a call of the gate `mutants` holds from its start to its end.
MUTANTS_LOCK = pathlib.PurePosixPath("target/mutants.lock")
# The configuration of the tool, and its one line that states how many mutants its patterns
# leave out. A pattern names no line of code, so it can meet a mutant that nobody examined:
# the gate counts what is left out, and fails at another number than this one.
MUTANTS_SETTINGS = pathlib.PurePosixPath(".cargo/mutants.toml")
MUTANTS_LEFT_OUT = re.compile(r"# Mutants left out: ([0-9]+)")
NO_STD_TARGET = "thumbv7em-none-eabihf"
MIRI_TARGETS = ("s390x-unknown-linux-gnu", "i686-unknown-linux-gnu")
# Under the interpreter the crate `chacha20` is built as its plain code. It is
# the reference of the generator of gefe, and it is also the generator with
# which the library for property tests draws its cases, in every crate. Built
# with the instructions of one kind of processor, one large property test of
# the 32-bit target runs out of addresses by itself (RFC 001, "Gates").
#
# The flag is passed on the command line and is declared to no compiler: a
# name that is misspelled here would be ignored in silence. What shows that
# it has an effect is that large test, which passes with it alone.
MIRI_FLAGS = '--cfg chacha20_backend="soft"'
# One test under the interpreter is ended after an hour, and counts as failed.
# A test that never ends is not noticed by the interpreter, and would otherwise
# never be named. The hour is counted in the time in which this script ran
# (see `Awake`): in the first whole run the slowest test took 44 minutes by
# the clock, and the guard had held the gate for 61 of every 100 seconds.
MIRI_TEST_SECONDS = 60 * 60
# The two marks of the interpreter, for a run of the gate for one target and for
# one test: half of the limit of the job and half of the hour above (RFC 001,
# "CI"; RFC 002, "Tools and gates"). With --ci a time above its mark fails the
# gate. Without it nothing is compared: the guard holds a developer's machine
# still, and other work runs on it.
MIRI_RUN_MARK_SECONDS = 90 * 60
MIRI_TEST_MARK_SECONDS = 30 * 60
# The gate looks at the clock this often while it waits for its tests, and a
# stretch between two looks that is longer than `MIRI_LOOK_SECONDS` was not
# spent running. A hold of the guard therefore counts for that much, and not
# for nothing: in the first whole run the guard held 152 times.
MIRI_WAIT_SECONDS = 0.5
MIRI_LOOK_SECONDS = 1.0

# The stress runs: one for each ceiling of a size (RFC 001, "Limits").
STRESS_RUNS = ("population", "offspring", "tournament", "genotype-length", "objectives")
# The stress allowance (ADR-0032): 30 minutes and 8 GiB for one run.
STRESS_SECONDS = 30 * 60
STRESS_BYTES = 8 * 2 ** 30
# The generations that a stress run completes, generation 0 among them, as its line says.
STRESS_GENERATIONS = 3

# The test that exists only in the fresh pass, in the package of joint tests.
FRESH_FLAG = "gefe_fresh_seeds"
FRESH_PACKAGE = "joint-tests"
FRESH_MARKER = "fresh_pass::the_fresh_pass_ran"

# The pinned runs of the joint tests are the tests of a module of this name, at any depth.
PINNED_MODULE = "pinned::"
PINNED_FOLDER = pathlib.PurePosixPath("joint-tests/pinned")

# The main branch of the remote, as it was last fetched.
REMOTE_MAIN = "origin/main"

# The settings of the formatter: the one file that the gate `fmt` lets it read.
FORMAT_SETTINGS = "rustfmt.toml"
# The file that the linter reads before `clippy.toml`, where it exists.
LINT_SETTINGS_BEFORE = ".clippy.toml"

# What a gate passes on from the caller's environment, with the reason for
# each. Nothing else reaches what a gate runs: no flag for the compiler, no
# wrapper for it, no setting of a test library, no other folder for the build.
PASSED_ON = {
    "linux": {
        "PATH": "where the system finds cargo, rustc, git and the tools",
        "HOME": "where rustup and Cargo keep the toolchains and the registry",
        "CARGO_HOME": "the same, where a machine keeps them elsewhere",
        "RUSTUP_HOME": "the same, where a machine keeps them elsewhere",
        "TMPDIR": "the folder for temporary files, where a system names one",
    },
    "darwin": {
        "PATH": "where the system finds cargo, rustc, git and the tools",
        "HOME": "where rustup and Cargo keep the toolchains and the registry",
        "CARGO_HOME": "the same, where a machine keeps them elsewhere",
        "RUSTUP_HOME": "the same, where a machine keeps them elsewhere",
        "TMPDIR": "the folder for temporary files, which macOS gives each user",
        "DEVELOPER_DIR": "where the system's linker is, where a machine has more than one",
        "SDKROOT": "the same",
    },
    "win32": {
        "PATH": "where the system finds cargo, rustc, git and the tools",
        "PATHEXT": "which files the system runs as programs",
        "SYSTEMROOT": "the system's own folder, which every program needs",
        "SYSTEMDRIVE": "the same",
        "WINDIR": "the same",
        "COMSPEC": "the system's command interpreter",
        "USERPROFILE": "where rustup and Cargo keep the toolchains and the registry",
        "HOMEDRIVE": "the same",
        "HOMEPATH": "the same",
        "CARGO_HOME": "the same, where a machine keeps them elsewhere",
        "RUSTUP_HOME": "the same, where a machine keeps them elsewhere",
        "APPDATA": "where programs of the system keep their settings",
        "LOCALAPPDATA": "the same",
        "PROGRAMDATA": "where the linker of the system is found",
        "PROGRAMFILES": "the same",
        "PROGRAMFILES(X86)": "the same",
        "TEMP": "the folder for temporary files",
        "TMP": "the same",
        "NUMBER_OF_PROCESSORS": "how many cores the machine has",
        "PROCESSOR_ARCHITECTURE": "which processor the machine has",
    },
}

VERSION_NAMES = ("rust", "nightly", "cargo-deny", "cargo-mutants", "mdbook")


class Failed(Exception):
    """A gate found something, or could not check. Its text is what the gate says."""


class Refused(Failed):
    """A gate did not start, because what it would check is not what it was asked for."""


def say(text=""):
    print(text)
    sys.stdout.flush()


def system():
    return sys.platform if sys.platform in PASSED_ON else "linux"


# ---------------------------------------------------------------------------
# tools/versions, and the minimum Rust version

def read_versions(root):
    """What tools/versions holds, as a dictionary."""
    path = pathlib.Path(root) / "tools" / "versions"
    values = {}
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        raise Failed("tools/versions cannot be read: %s" % error)
    for number, line in enumerate(text.splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        name, separator, value = line.partition("=")
        name, value = name.strip(), value.strip()
        if not separator or not re.fullmatch(r"[a-z][a-z0-9-]*", name) or not re.fullmatch(r"[A-Za-z0-9.-]+", value):
            raise Failed("tools/versions, line %d: not of the form `name = value`" % number)
        if name in values:
            raise Failed("tools/versions, line %d: `%s` a second time" % (number, name))
        values[name] = value
    for name in VERSION_NAMES:
        if name not in values:
            raise Failed("tools/versions names no `%s`" % name)
    return values


def minimum_rust(root):
    """The minimum Rust version: the `rust-version` of the workspace."""
    try:
        table = tomllib.loads((pathlib.Path(root) / "Cargo.toml").read_text(encoding="utf-8"))
        return str(table["workspace"]["package"]["rust-version"])
    except (OSError, KeyError, tomllib.TOMLDecodeError) as error:
        raise Failed("the workspace names no `rust-version`: %s" % error)


# ---------------------------------------------------------------------------
# The environment of what a gate runs

def environment(caller, toolchain, *, jobs, offline, root):
    """The whole environment of a child of a gate.

    From the caller only the fixed list. The rest is set here, and is the same
    on every machine.
    """
    env = passed_on(caller)
    # Which toolchain runs, and that none is fetched on the way.
    env["RUSTUP_TOOLCHAIN"] = toolchain
    env["RUSTUP_AUTO_INSTALL"] = "0"
    # A configuration file of Cargo outside the repository can name flags for
    # the compiler, a wrapper for it, and other folders for the build. A
    # variable goes before such a file, also an empty one, so each is set here.
    # These are the settings that `OUTSIDE_SET_HERE` lets such a file hold.
    env["RUSTFLAGS"] = ""
    env["RUSTDOCFLAGS"] = ""
    env["RUSTC_WRAPPER"] = ""
    env["RUSTC_WORKSPACE_WRAPPER"] = ""
    env["CARGO_TARGET_DIR"] = str(pathlib.Path(root) / "target")
    # What a build writes on its way, which newer versions of Cargo can keep elsewhere.
    env["CARGO_BUILD_BUILD_DIR"] = str(pathlib.Path(root) / "target")
    # What Cargo prints. A gate reads it: the lines of the tests say whether
    # the fresh pass ran and how many pinned runs there were, and with `quiet`
    # from such a file a test program prints no such line.
    env["CARGO_TERM_QUIET"] = "false"
    env["CARGO_TERM_VERBOSE"] = "false"
    env["CARGO_TERM_COLOR"] = "never"
    env["CARGO_TERM_PROGRESS_WHEN"] = "never"
    env["CARGO_TERM_PROGRESS_TERM_INTEGRATION"] = "false"
    env["CARGO_TERM_HYPERLINKS"] = "false"
    env["CARGO_TERM_UNICODE"] = "false"
    # Whether the network is used is the caller's option, and no file's setting.
    env["CARGO_NET_OFFLINE"] = "true" if offline else "false"
    # The lists of forbidden methods and macros are those of this repository.
    env["CLIPPY_CONF_DIR"] = str(root)
    # A script of gefe reads and writes text as UTF-8, leaves no compiled file
    # behind, and reads none from a folder of such files: see `NO_COMPILED_FILES`.
    env["PYTHONUTF8"] = "1"
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    env["PYTHONPYCACHEPREFIX"] = str(pathlib.Path(root) / NO_COMPILED_FILES)
    if jobs is not None:
        env["CARGO_BUILD_JOBS"] = str(jobs)
        env["RUST_TEST_THREADS"] = str(jobs)
    return env


def passed_on(caller):
    """What of the caller's environment reaches a child: the fixed list, and nothing else."""
    return {name: caller[name] for name in PASSED_ON[system()] if name in caller}


# What a configuration file of Cargo from outside the repository may set. A
# gate cannot switch such a file off, so it reads it, and runs nothing where
# the file sets something that these three lists do not name.
#
# 1. Whole tables that change how Cargo reaches the network, and nothing that
#    is built or run.
OUTSIDE_TABLES = ("http", "registries", "registry")
# 2. Single settings that change no result: how many jobs run at once, which
#    program fetches, and how often a fetch is tried again.
OUTSIDE_KEYS = {"build": ("jobs",), "net": ("git-fetch-with-cli", "retry")}
# 3. Settings that never arrive, because `environment` sets a variable for
#    each, and a variable goes before a file: setting -> its variables.
OUTSIDE_SET_HERE = {
    "build": {
        "build-dir": ("CARGO_BUILD_BUILD_DIR",),
        "rustc-workspace-wrapper": ("RUSTC_WORKSPACE_WRAPPER",),
        "rustc-wrapper": ("RUSTC_WRAPPER",),
        "rustdocflags": ("RUSTDOCFLAGS",),
        "rustflags": ("RUSTFLAGS",),
        "target-dir": ("CARGO_TARGET_DIR",),
    },
    "net": {"offline": ("CARGO_NET_OFFLINE",)},
    "term": {
        "color": ("CARGO_TERM_COLOR",),
        "hyperlinks": ("CARGO_TERM_HYPERLINKS",),
        # Without progress, its width does not matter.
        "progress": ("CARGO_TERM_PROGRESS_WHEN", "CARGO_TERM_PROGRESS_TERM_INTEGRATION"),
        "quiet": ("CARGO_TERM_QUIET",),
        "unicode": ("CARGO_TERM_UNICODE",),
        "verbose": ("CARGO_TERM_VERBOSE",),
    },
}


def temporary_folder(env):
    """The folder for temporary files, as a program that runs with `env` finds it."""
    if system() == "win32":
        for name in ("TMP", "TEMP", "USERPROFILE"):
            if env.get(name):
                return pathlib.Path(env[name])
        return None
    return pathlib.Path(env.get("TMPDIR") or "/tmp")


def settings_from_outside(caller, root, beside=()):
    """The configuration files of Cargo that a build here reads and that are no files of the repository.

    Cargo reads `.cargo/config.toml` in the folder it runs in, in every folder
    above it, and in its own folder of the user. The one of the repository is
    a file of the project where git tracks it, and one from outside where git
    does not: a rule of ignoring of that machine can hide it from a status.

    `beside`: further folders in which a gate lets Cargo run, each read with
    the folders above it.
    """
    root = pathlib.Path(root).resolve()
    folders = [above / ".cargo" for above in root.parents]
    for start in beside:
        start = pathlib.Path(start).resolve()
        folders += [start / ".cargo"] + [above / ".cargo" for above in start.parents]
    home = caller.get("CARGO_HOME")
    try:
        # Cargo reads a path that does not start at the top against the folder
        # that it runs in, and a gate runs it in the repository.
        folders.append(root / home if home else pathlib.Path.home() / ".cargo")
    except RuntimeError:
        pass          # no folder of the user is known, and so Cargo has none either
    found = []
    for name in ("config.toml", "config"):
        path = root / ".cargo" / name
        try:
            if path.is_file() and not tracked(root, path, caller):
                found.append(path)
        except OSError:
            pass
    for folder in folders:
        for name in ("config.toml", "config"):
            path = folder / name
            try:
                if path.is_file() and path not in found:
                    found.append(path)
            except OSError:
                pass
    return found


def tracked(root, path, caller):
    """Whether git tracks `path` in the repository at `root`."""
    try:
        done = subprocess.run([*GIT, "-C", str(root), "ls-files", "--error-unmatch", "--",
                               path.relative_to(root).as_posix()], capture_output=True, env=passed_on(caller))
    except OSError:
        return False
    return done.returncode == 0


def set_from_outside(path):
    """What a configuration file of Cargo sets that a gate cannot switch off, as a list of names.

    Everything that the three lists above do not name: a runner for the tests,
    a linker, a profile, a patch of a dependency, variables for what is run,
    an alias. A file that cannot be read sets what nobody knows.
    """
    try:
        table = tomllib.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        return ["something that cannot be read (%s)" % error]
    found = []
    for key, below in table.items():
        if key in OUTSIDE_TABLES:
            continue
        named = set(OUTSIDE_KEYS.get(key, ())) | set(OUTSIDE_SET_HERE.get(key, {}))
        if named and isinstance(below, dict):
            found += ["`%s.%s`" % (key, name) for name in below if name not in named]
        else:
            found.append("`%s`" % key)
    return found


# How a gate asks git. The objects are read as they are stored: a machine can
# keep an object in the place of another one, and what is pushed is what is
# stored. Two names that differ in the case of a letter are two names: a copy
# with the setting of a system that takes them for one hides a new file beside
# a committed one. The summary of the history that git keeps in a file is not
# asked: a damaged one names another tree for the commit, and the index then
# looks like the commit where it is not.
#
# The other two settings are a precaution, which no self-test holds: with the
# git that this was written with, the commands below ask neither a program
# that watches the files, nor git's list of the files that it has not seen.
GIT = ("git", "--no-replace-objects", "-c", "core.ignoreCase=false", "-c", "core.fsmonitor=false",
       "-c", "core.untrackedCache=false", "-c", "core.commitGraph=false")

# The file in which a folder lists what git ignores below it.
IGNORE_LIST = ".gitignore"


# What is said of a list of ignored files that the commit does not hold, with what to do.
A_LIST_AT_THE_TOP = "a list of ignored files that the commit does not hold: commit it or remove it"
A_LIST_BELOW = ("a list of ignored files that the commit does not hold: commit it, remove it, or name its folder "
                "in the file that `git rev-parse --git-path info/exclude` names")


class NotCompared(str):
    """Why a tree could not be compared with its commit, where a list names what the tree holds other than it."""


def other_than_the_commit(root, env):
    """What the tree at `root` holds other than its commit: a list, each a path with what is other.

    The files are compared here, byte for byte, with what the commit holds,
    and with their mode where the system has one. git is not asked for a
    status. A status takes shortcuts, and a setting of a machine turns each
    into a place where a change is not seen: a mark on a file that tells git
    not to compare it, a program that watches the files and reports nothing,
    the times of a file taken in the place of its content, another folder
    named as the tree.

    A file that git has not seen yet counts, and so does a file that the index
    holds in another state than the commit. A file that a rule of ignoring
    names does not: a rule that the commit holds, or one that a machine keeps
    for itself. A list of such rules that the commit does not hold counts
    in every folder that no rule hides, whatever rule names the list itself:
    that is every folder in which git reads it, and some in which it does not.
    A folder of the commit that is a link counts: its files would be read from
    another place.

    Where the comparison cannot be made, the list holds one `NotCompared`,
    which says why: it is never empty for a tree that nobody compared.
    """
    def ask(*arguments, given=None, statuses=(0,)):
        done = subprocess.run([*GIT, "-C", str(root), *arguments], capture_output=True, env=env, input=given)
        if done.returncode not in statuses:
            raise OSError("git %s ended with status %d: %s"
                          % (arguments[0], done.returncode, done.stderr.decode("utf-8", "replace").strip()))
        return done.stdout

    def names(listed):
        return [os.fsdecode(name) for name in listed.split(b"\0") if name]

    try:
        # git says so itself, and in no form of a path that would have to be read here: a
        # git of another kind than the Python writes the same folder in another way.
        if ask("rev-parse", "--is-inside-work-tree").strip() != b"true" or ask("rev-parse", "--show-prefix").strip():
            top = os.fsdecode(ask("rev-parse", "--show-toplevel")).rstrip("\r\n")
            return [NotCompared("git takes %s as the tree, and the gate runs in %s" % (top, root))]
        entries = []
        for entry in ask("ls-tree", "-r", "-z", "HEAD").split(b"\0"):
            if entry:
                facts, _, name = entry.partition(b"\t")
                mode, kind, identity = facts.split()
                entries.append((mode.decode("ascii"), kind.decode("ascii"), identity, os.fsdecode(name)))
        files = [entry for entry in entries if entry[1] == "blob"]
        stored = stored_contents(ask("cat-file", "--batch", given=b"".join(e[2] + b"\n" for e in files)),
                                 [entry[2] for entry in files])
        found = ["%s (another repository, which is not compared)" % name
                 for _, kind, _, name in entries if kind != "blob"]
        folders = sorted({str(folder) for entry in entries for folder in pathlib.PurePosixPath(entry[3]).parents}
                         - {"."})
        found += ["%s (a link, where the commit holds a folder)" % folder for folder in folders
                  if is_link(pathlib.Path(root) / folder)]
        for (mode, _, _, name), content in zip(files, stored):
            other = other_than_stored(pathlib.Path(root) / name, mode, content)
            if other:
                found.append("%s (%s)" % (name, other))
        seen = {entry[3] for entry in entries}
        named = {text.rsplit(" (", 1)[0] for text in found}
        found += ["%s (the index holds another state)" % name
                  for name in names(ask("diff-index", "--cached", "--name-only", "--no-renames", "-z", "HEAD"))
                  if name not in named]
        found += ["%s (git has not seen it)" % name
                  for name in names(ask("ls-files", "--others", "--exclude-standard", "-z")) if name not in seen]
        # Every list of rules that git has not seen, also one that a rule hides. git reads such a
        # list where no rule hides the folder that holds it, whatever rule names the list itself.
        # A folder that a tool keeps for itself, with a list of its own in it, is hidden as a whole.
        # The name in any case of its letters: a system that takes two such names for one hands
        # git the file whatever its case.
        lists = [name for name in ask("ls-files", "--others", "-z", "--",
                                      ":(glob,icase)**/" + IGNORE_LIST).split(b"\0") if name]
        read = [name for name in lists if b"/" not in name]
        below = [name for name in lists if b"/" in name]
        if below:
            # Each folder is given as a path from here. git reads what it is given as a pattern,
            # and a folder can have a name that is a pattern for another folder: `:(top)target`
            # would be asked as `target`. The status is 1 where git ignores none of the folders.
            read += in_folders_that_git_reads(below, ask(
                "check-ignore", "--verbose", "--non-matching", "-z", "--stdin", statuses=(0, 1),
                given=b"".join(b"./" + name.rpartition(b"/")[0] + b"\0" for name in below)))
        for name in sorted(os.fsdecode(name) for name in read):
            if "%s (git has not seen it)" % name not in found:
                found.append("%s (%s)" % (name, A_LIST_BELOW if "/" in name else A_LIST_AT_THE_TOP))
    except (OSError, ValueError) as error:
        return [NotCompared("the tree could not be compared with the commit (%s)" % error)]
    return found


def in_folders_that_git_reads(lists, answer):
    """Of `lists`, those in a folder that no rule hides, from what `git check-ignore` answered for the folders.

    For each folder, git answers with four texts: the list that holds the rule
    which decides, its line, the rule, the folder. The first three are empty
    where no rule names the folder, and a rule that begins with `!` takes a
    folder out again.
    """
    texts = answer.split(b"\0")
    if len(texts) != 4 * len(lists) + 1:
        raise ValueError("git answered for %d folders in another form than it was asked in" % len(lists))
    return [name for name, rule in zip(lists, texts[2::4]) if not rule or rule.startswith(b"!")]


# The mark that Windows gives a folder which is a link of its second kind, a junction.
JUNCTION = 0xA0000003


def is_link(path):
    """Whether a folder is a link to another place, of either kind that a system has."""
    if os.path.islink(path):
        return True
    try:
        # Only Windows has this fact about a file. Python names a junction by a function of
        # its own from version 3.12 on, and the gate runs from 3.11 on.
        return os.lstat(path).st_reparse_tag == JUNCTION
    except (OSError, AttributeError):
        return False


def shortly(found):
    """The first five of what was found, and whether there is more."""
    return ", ".join(found[:5]) + (" and more" if len(found) > 5 else "")


def stored_contents(answer, asked):
    """The contents of the objects that were asked for, from what `git cat-file --batch` answered."""
    found, at = [], 0
    for identity in asked:
        end = answer.index(b"\n", at)
        if answer[at:end].endswith(b" missing"):
            raise ValueError("git does not hold the object %s" % answer[at:end].split()[0].decode("ascii"))
        answered, _, size = answer[at:end].split()
        # Each answer is read at the place that the one before it gives. A place that is off by
        # a byte gives another name, and then no content is taken for that of another object.
        if answered != identity:
            raise ValueError("git answered for another object than %s" % identity.decode("ascii"))
        found.append(answer[end + 1:end + 1 + int(size)])
        at = end + 1 + int(size) + 1
    return found


def other_than_stored(path, mode, content):
    """What is other about the file at `path` than the mode and the content that the commit holds, or None."""
    try:
        state = os.lstat(path)
    except OSError:
        return "missing"
    link = mode == "120000"
    if link and stat.S_ISLNK(state.st_mode):
        return None if os.fsencode(os.readlink(path)) == content else "changed"
    # A system without links checks a link out as a file that holds its target.
    if not stat.S_ISREG(state.st_mode) or (link and os.name == "posix"):
        return "of another kind"
    try:
        held = path.read_bytes()
    except OSError:
        return "not to be read"
    if held != content:
        return "changed"
    if os.name == "posix" and not link and (mode == "100755") != bool(state.st_mode & stat.S_IXUSR):
        return "of another mode"
    return None


# ---------------------------------------------------------------------------
# Toolchains

def rustc_version(env, root):
    """The version line of the compiler that runs with `env`, or None."""
    try:
        done = subprocess.run(["rustc", "--version"], env=env, cwd=str(root), capture_output=True, text=True)
    except OSError:
        return None
    if done.returncode != 0:
        return None
    return done.stdout.strip()


def installed_toolchains(env, root):
    """The names of the toolchains that rustup has, without the platform. Empty without rustup."""
    try:
        done = subprocess.run(["rustup", "toolchain", "list"], env=env, cwd=str(root),
                              capture_output=True, text=True)
    except OSError:
        return []
    if done.returncode != 0:
        return []
    return [line.split()[0] for line in done.stdout.splitlines() if line.strip()]


def numbers(version):
    found = re.match(r"(\d+)\.(\d+)(?:\.(\d+))?", version)
    return (int(found.group(1)), int(found.group(2)), int(found.group(3) or 0)) if found else None


# ---------------------------------------------------------------------------
# A run of one gate

class Gate:
    """One call of one gate."""

    def __init__(self, name, *, root=ROOT, ci=False, offline=False, caller=None, targets=MIRI_TARGETS):
        self.name = name
        self.targets = tuple(targets)  # of the interpreter: all of them, or the one that was asked for
        self.root = pathlib.Path(root)
        self.ci = ci
        self.offline = offline
        self.caller = dict(os.environ if caller is None else caller)
        self.versions = read_versions(self.root)
        self.compiler = None      # the version line of the compiler that this gate ran with
        self.env = None
        self.notes = []           # what the last line adds
        self.asked_workspace = None  # what cargo says about the workspace, once it was asked
        self.clock = time.monotonic  # by which the gate `miri` takes the time of a run
        self.largest = 0          # the largest resident memory of one process of a test under the interpreter

    # -- the toolchain ------------------------------------------------------

    def use(self, toolchain, accept, wanted):
        """Run with `toolchain`. `accept` says whether the compiler that answers is the wanted one."""
        jobs = None if self.ci else heavy.jobs()
        self.env = environment(self.caller, toolchain, jobs=jobs, offline=self.offline, root=self.root)
        # The tool for mutation testing builds in a copy under the folder for temporary files.
        beside = [temporary_folder(self.env)] if self.name == "mutants" else []
        outside = settings_from_outside(self.caller, self.root, [folder for folder in beside if folder])
        for path in outside:
            arrives = set_from_outside(path)
            if arrives:
                raise Refused("NOT RUN: Cargo reads %s, which is no file of the repository, and it sets %s. That "
                              "can change what is built or what a test runs, and a gate cannot switch it off. "
                              "Take the setting out of that file while a gate runs. What such a file may hold "
                              "is how Cargo reaches the network, the number of jobs, and what a gate sets "
                              "itself: the page Development has the lists" % (path, ", ".join(arrives)))
        found = rustc_version(self.env, self.root)
        if found is None or not accept(found):
            self.compiler = found or "no compiler"
            raise Refused("NOT RUN: this gate runs with %s, and the compiler that answers is: %s"
                          % (wanted, found or "none. Is the toolchain `%s` installed?" % toolchain))
        self.compiler = found
        say("gate %s: %s" % (self.name, found))
        note = "Cargo also reads %d configuration file%s from outside the repository" \
               % (len(outside), "" if len(outside) == 1 else "s")
        if outside and note not in self.notes:
            # The names stay out of the last line, which is quoted elsewhere: they are paths of this machine.
            for path in outside:
                say("gate %s: Cargo also reads %s, which is no file of the repository. It sets only what "
                    "changes no result, and what a gate sets itself" % (self.name, path))
            self.notes.append(note)

    def use_stable(self):
        version = self.versions["rust"]
        self.use(version, lambda line: line.split()[1:2] == [version],
                 "rustc %s, the compiler of tools/versions" % version)

    def use_minimum(self):
        minimum = minimum_rust(self.root)
        probe = environment(self.caller, self.versions["rust"], jobs=None, offline=True, root=self.root)
        names = [n for n in installed_toolchains(probe, self.root)
                 if re.fullmatch(re.escape(minimum) + r"(\.\d+)?-.*", n) or n == minimum]
        # `1.89` before `1.89.0`, and the highest patch release of those.
        names.sort(key=lambda n: (numbers(n) or (0, 0, 0), n))
        toolchain = names[-1] if names else minimum

        def accept(line):
            got = numbers(line.split()[1]) if len(line.split()) > 1 else None
            return got is not None and got[:2] == numbers(minimum)[:2] and "nightly" not in line
        self.use(toolchain, accept, "rustc %s, the minimum Rust version of the workspace" % minimum)

    def use_nightly(self):
        name = self.versions["nightly"]
        dated = re.fullmatch(r"nightly-(\d{4})-(\d\d)-(\d\d)", name)
        if not dated:
            raise Failed("tools/versions: `nightly` is not of the form nightly-YYYY-MM-DD")
        day = datetime.date(int(dated.group(1)), int(dated.group(2)), int(dated.group(3)))

        def accept(line):
            # A nightly toolchain is built from the commits of the day before its date.
            found = re.search(r"-nightly \([0-9a-f]+ (\d{4})-(\d\d)-(\d\d)\)", line)
            if not found:
                return False
            built = datetime.date(int(found.group(1)), int(found.group(2)), int(found.group(3)))
            return datetime.timedelta(0) <= day - built <= datetime.timedelta(days=2)
        self.use(name, accept, "the toolchain %s of tools/versions" % name)

    def use_latest(self):
        probe = environment(self.caller, self.versions["rust"], jobs=None, offline=True, root=self.root)
        best = None
        for name in installed_toolchains(probe, self.root):
            if not re.match(r"(stable|\d+\.\d+(\.\d+)?)-", name):
                continue
            env = dict(probe, RUSTUP_TOOLCHAIN=name)
            line = rustc_version(env, self.root)
            if line is None or "nightly" in line or "beta" in line:
                continue
            got = numbers(line.split()[1])
            if got is not None and (best is None or got > best[0]):
                best = (got, name)
        if best is None:
            raise Refused("NOT RUN: no stable toolchain is installed with rustup")
        self.use(best[1], lambda line: True, "the newest stable compiler that is installed")

    # -- running ------------------------------------------------------------

    def run(self, command, *, what=None, echo=True, check=True, env=None, limit=None):
        """Run a command of a gate. Raises Failed where it ends with another status than 0.

        What the command writes passes through this script, line by line, so
        that the output of a gate is one text in one order.
        """
        say("$ %s" % " ".join(str(c) for c in command))
        try:
            outcome = child.run(command, env=env or self.env, cwd=self.root, capture=True, echo=echo,
                                limit=limit)
        except OSError as error:
            raise Failed("%s cannot be started: %s" % (command[0], error))
        if check and outcome.status != 0:
            raise Failed("%s ended with status %d" % (what or " ".join(str(c) for c in command[:3]),
                                                       outcome.status))
        return outcome

    def cargo(self, *arguments, **options):
        return self.run(["cargo", *arguments], **options)

    def python(self, *arguments, **options):
        return self.run([sys.executable, "-B", *arguments], **options)

    def tool(self, name, command, version_of):
        """Hold that the tool `name` is the one of tools/versions."""
        wanted = self.versions[name]
        try:
            done = subprocess.run(version_of, env=self.env, cwd=str(self.root), capture_output=True, text=True)
            line = done.stdout.strip() if done.returncode == 0 else ""
        except OSError:
            line = ""
        found = line.split()[-1].lstrip("v") if line else None
        if found != wanted:
            raise Refused("NOT RUN: tools/versions names %s %s, and what answers is: %s"
                          % (name, wanted, line or "nothing. Is %s installed?" % command))
        say("gate %s: %s %s" % (self.name, name, wanted))
        self.notes.append("%s %s" % (name, wanted))

    def workspace(self):
        """What Cargo says about the workspace, without its dependencies."""
        done = subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"],
                              env=dict(self.env, CARGO_NET_OFFLINE="true"), cwd=str(self.root),
                              capture_output=True, text=True, encoding="utf-8")
        if done.returncode != 0:
            raise Failed("the workspace cannot be read: %s" % done.stderr.strip())
        return json.loads(done.stdout)

    def test_programs(self, package):
        """The test programs of a package, each as the options that select it alone."""
        if self.asked_workspace is None:
            self.asked_workspace = self.workspace()
        return test_programs(self.asked_workspace, package)

    def packages(self):
        """The packages of the workspace: name -> (folder relative to the root, names it depends on)."""
        raw = self.workspace()
        members = set(raw["workspace_members"])
        root = pathlib.Path(raw["workspace_root"])
        found = {}
        for package in raw["packages"]:
            if package["id"] in members:
                folder = pathlib.Path(package["manifest_path"]).parent.relative_to(root)
                found[package["name"]] = (pathlib.PurePosixPath(folder.as_posix()),
                                          {d["name"] for d in package["dependencies"]})
        return {name: (folder, needs & set(found)) for name, (folder, needs) in found.items()}

    def commit(self):
        try:
            # Without the caller's variables of git, which can name another repository.
            env = passed_on(self.caller)
            head = subprocess.run([*GIT, "-C", str(self.root), "rev-parse", "HEAD"],
                                  capture_output=True, text=True, env=env)
        except OSError:
            return "no commit"
        if head.returncode != 0:
            return "no commit"
        changed = " with changes that are not committed" if other_than_the_commit(self.root, env) else ""
        return "commit %s%s" % (head.stdout.strip()[:12], changed)

    def last_line(self, result):
        parts = ["gate %s: %s" % (self.name, result), self.commit(), self.compiler or "no compiler",
                 "%s %s" % (platform.system(), platform.machine())]
        return " | ".join(parts + self.notes)

    # -- the gates ----------------------------------------------------------

    def fmt(self):
        self.use_stable()
        # `cargo fmt` reads no lock file and writes none, so it takes no `--locked`.
        # rustfmt looks for its settings beside each source, in every folder above
        # it, and in the folders of the user. It is given the file of the
        # repository, and then reads no other.
        self.cargo("fmt", "--all", "--check", "--", "--config-path", str(self.root / FORMAT_SETTINGS),
                   what="the check of the formatting")

    def lint(self, packages=None):
        self.use_stable()
        selection = sum((["-p", name] for name in packages), []) if packages is not None else ["--workspace"]
        if packages is not None and not packages:
            return
        hidden = self.root / LINT_SETTINGS_BEFORE
        if hidden.exists() or hidden.is_symlink():
            raise Refused("NOT RUN: the repository holds `%s`, whether git tracks it or not. Clippy reads it in "
                          "the place of `clippy.toml`, and the lists of forbidden methods and macros would not "
                          "be read. Remove it" % LINT_SETTINGS_BEFORE)
        # Every warning is an error: those of the compiler and of the linter, and
        # those of Cargo about a manifest.
        self.cargo("clippy", "--locked", *selection, "--all-targets", "--config", 'build.warnings="deny"',
                   what="the lints")

    def test(self, packages=None, fresh=False):
        self.use_stable()
        if packages is not None and not packages:
            return
        selection = sum((["-p", name] for name in packages), []) if packages is not None else ["--workspace"]
        env = dict(self.env)
        if fresh:
            # The flag is declared to the compiler in the manifest of the workspace.
            env["RUSTFLAGS"] = "--cfg %s" % FRESH_FLAG
            self.notes.append("fresh seeds")
        for build in ([], ["--release"]):
            kind = "release" if build else "debug"
            self.cargo("test", "--locked", *selection, *build, env=env, what="the tests of the %s build" % kind)
            if fresh:
                # The marker is asked for by itself, in its package: the same test in
                # another package would show nothing about this one.
                outcome = self.cargo("test", "--locked", "-p", FRESH_PACKAGE, *build, "--lib", "--",
                                     "--exact", FRESH_MARKER, env=env, check=False)
                if outcome.status != 0 or not fresh_marker_ran(outcome.output):
                    raise Failed("the test `%s` of %s did not run in the %s build, so this was not the "
                                 "fresh pass" % (FRESH_MARKER, FRESH_PACKAGE, kind))

    def nostd(self):
        self.use_stable()
        self.cargo("build", "--locked", "--target", NO_STD_TARGET,
                   *sum((["-p", name] for name in CORE_CRATES), []),
                   what="the build for %s" % NO_STD_TARGET)

    def msrv(self):
        self.use_minimum()
        self.cargo("build", "--locked", "--workspace", "--all-targets", what="the build")
        self.cargo("test", "--locked", "--workspace", what="the tests")

    def rules(self):
        self.use_stable()
        tools = self.root / "tools"
        for folder in (tools, tools / "checks"):
            relative = folder.relative_to(self.root).as_posix()
            if not list(folder.glob("test_*.py")):
                raise Failed("%s holds no self-test" % relative)
            self.python("-m", "unittest", "discover", "-s", relative, "-t", relative, "-p", "test_*.py",
                        what="the self-tests of %s" % relative)
        self.python("tools/checks/run.py", what="the checks")

    def deny(self):
        self.use_stable()
        self.tool("cargo-deny", "cargo-deny", ["cargo", "deny", "--version"])
        offline = ["--offline"] if self.offline else []
        if self.offline:
            self.notes.append("offline: the advisories are those of the last fetch")
        self.cargo("deny", "--manifest-path", "Cargo.toml", "--locked", *offline, "check", what="cargo-deny")

    def docs(self):
        self.use_stable()
        self.tool("mdbook", "mdbook", ["mdbook", "--version"])
        tests = sorted((self.root / "docs" / "tools").glob("test_*.py"))
        if not tests:
            raise Failed("docs/tools holds no test")
        for test in tests:
            self.python(test.relative_to(self.root).as_posix(), what="the tests of the tools of the documentation")
        self.generated_pages()
        self.python("docs/tools/check.py", ".", what="the checks of the documentation")
        self.python("docs/tools/links.py", ".", what="the check of the links")
        self.run(["mdbook", "build", "docs", "--dest-dir", str(self.root / "target" / "book")],
                 what="the build of the book")
        env = dict(self.env, RUSTDOCFLAGS="-D warnings")
        self.cargo("doc", "--locked", "--workspace", "--no-deps", "--config", 'build.warnings="deny"', env=env,
                   what="the API documentation")

    def generated_pages(self):
        """Run the generator of the documentation, and fail where it changed a page."""
        pages = self.root / "docs" / "src"
        before = {p: p.read_bytes() for p in sorted(pages.rglob("*")) if p.is_file()}
        self.python("docs/tools/generate.py", ".", what="the generator of the documentation")
        after = {p: p.read_bytes() for p in sorted(pages.rglob("*")) if p.is_file()}
        stale = sorted(p.relative_to(self.root).as_posix() for p in set(before) | set(after)
                       if before.get(p) != after.get(p))
        if stale:
            raise Failed("the generated pages were not up to date: %s. They are written now: commit them"
                         % ", ".join(stale))

    def programs(self, package, selection, missing):
        """Build programs of a package in a release build, and return name -> path."""
        outcome = self.cargo("build", "--locked", "--release", "-p", package, *selection,
                             "--message-format", "json-render-diagnostics", echo=False, check=False)
        found = {}
        for line in outcome.output.splitlines():
            if not line.startswith("{"):
                say(line)
                continue
            try:
                message = json.loads(line)
            except ValueError:
                continue
            if message.get("reason") == "compiler-artifact" and message.get("executable") \
                    and "bin" in message["target"]["kind"]:
                found[message["target"]["name"]] = message["executable"]
        if outcome.status != 0 or not found:
            raise Failed(missing)
        return found

    def started_plainly(self):
        """A gate that calls the guard by itself is not started through the guard.

        A pause from outside is one that it cannot see: it would be in a time that the gate measures,
        or in the time limit of a tool. And the guard inside would wait for the one outside.
        """
        if self.caller.get(heavy.UNDER_GUARD) == "1":
            raise Failed("the gate %s calls the guard by itself, and was started through the guard. "
                         "Start it plainly: python3 tools/gate.py %s" % (self.name, self.name))

    def guarded(self, command, *, timing, limit=None):
        """Run through the guard on a developer's machine, and plainly with --ci."""
        # As a shell takes it: the name of a mutant holds blanks, and signs that a shell reads.
        say("$ %s" % shlex.join(str(c) for c in command))
        if self.ci:
            return child.run(command, env=self.env, cwd=self.root, limit=limit, capture=True), None
        try:
            outcome, report = heavy.run(command, env=self.env, cwd=self.root, timing=timing, limit=limit,
                                        capture=True, lock_path=self.root / "target" / "heavy.lock", say=say)
        except heavy.Busy as busy:
            raise Failed("the guard did not start the run: %s" % busy)
        say(report.line())
        self.notes.append(report.line())
        if outcome is None:
            raise Failed("the run is void: the temperature passed the threshold in each of %d attempts"
                         % report.attempts)
        return outcome, report

    def stress(self):
        self.started_plainly()
        self.use_stable()
        program = self.programs("joint-tests", ["--bin", "stress"],
                                "the program `stress` of joint-tests does not exist, or does not build: "
                                "there is nothing to run")["stress"]
        failures = []
        rows = []
        for name in STRESS_RUNS:
            outcome, _ = self.guarded([program, name], timing=True, limit=STRESS_SECONDS)
            peak = "unknown" if outcome.peak is None else "%.2f GiB" % (outcome.peak / 2 ** 30)
            rows.append("stress %-16s %8.1f s  %12s  status %d" % (name, outcome.seconds, peak, outcome.status))
            say(rows[-1])
            if outcome.ended:
                failures.append("%s: above the stress allowance of %d minutes, and ended" %
                                (name, STRESS_SECONDS // 60))
            elif outcome.status != 0:
                failures.append("%s: ended with status %d" % (name, outcome.status))
            elif not stress_line(outcome.output, name):
                # A program that did nothing ends with status 0 too, in no time and with little memory.
                failures.append("%s: ended with status 0 and did not write its line, so it counts as not run. "
                                "Exactly one line that begins with `stress ` is expected: `stress %s: the "
                                "ceiling N, %d generations completed, N evaluations, genotype length N, "
                                "objectives N`" % (name, name, STRESS_GENERATIONS))
            elif outcome.peak is None:
                failures.append("%s: the peak of memory could not be read" % name)
            elif outcome.peak > STRESS_BYTES:
                failures.append("%s: %s is above the stress allowance of %d GiB"
                                % (name, peak, STRESS_BYTES // 2 ** 30))
        say("\n".join(rows))
        if failures:
            raise Failed("; ".join(failures))
        self.notes.append("%d stress runs" % len(rows))

    def bench(self):
        self.started_plainly()
        self.use_stable()
        programs = self.programs("benches", ["--bins"],
                                 "the package of benchmarks has no program, or does not build: "
                                 "there is no workload to run")
        for name in sorted(programs):
            outcome, _ = self.guarded([programs[name]], timing=True)
            if outcome.status != 0:
                raise Failed("the benchmark %s ended with status %d" % (name, outcome.status))
        self.notes.append("%d benchmark programs" % len(programs))

    def mutants(self):
        self.started_plainly()
        self.use_stable()
        self.tool("cargo-mutants", "cargo-mutants", ["cargo", "mutants", "--version"])
        # The tool only warns of a package that the workspace does not have, and ends with 0.
        packages = self.packages()
        absent = [name for name in CHECKED_CRATES if name not in packages]
        if absent:
            raise Failed("the workspace has no package %s, so nothing of it is mutated" % ", ".join(absent))
        # One call of this gate at a time in one copy of the repository, and the second does not
        # wait: it would remove the records of the first, and the folder in which the first builds.
        # A mutant whose build fails so is named as one that does not build, and no test judges it.
        # The lock is held before anything is removed, and the system gives it back with its holder.
        place = self.root.joinpath(*MUTANTS_LOCK.parts)
        if place.is_symlink():
            raise Failed("%s is a link, and the gate does not follow it. Remove it" % MUTANTS_LOCK)
        lock = heavy.Lock(place)
        try:
            held = lock.take()
        except OSError as error:
            raise Failed("%s is not opened: %s" % (MUTANTS_LOCK, error))
        if not held:
            raise Failed("another call of the gate mutants is at work in this copy of the repository: it "
                         "holds %s. Nothing was removed, and nothing was run" % MUTANTS_LOCK)
        try:
            self.mutants_alone()
        finally:
            lock.give_back()

    def mutants_alone(self):
        """The gate `mutants`, where it holds its lock."""
        # The record of the runs that judged again, of an earlier call: what is found there after
        # this call is of this call.
        again = self.root / "target" / "mutants-again"
        emptied(again)
        # The tool ends with 0 only where no mutant was missed and none ran out of time. A mutant
        # that changes nothing is named in the tool's configuration, with the reason beside it.
        command = ["cargo", "mutants", *sum((["--package", name] for name in CHECKED_CRATES), []),
                   "--cargo-arg=--locked", "--no-shuffle", "--colors", "never"]
        # The tool makes no mutant of a function that a source marks with `mutants::skip`, with the
        # configuration and without it: the count below does not see such a function. So no source
        # that the tool mutates holds the word. The sources are those that the tool itself names.
        marked = marked_to_skip(self.root, self.mutated_files(command))
        if marked:
            raise Failed("a source that cargo-mutants mutates holds the word `mutants`: %s. With `mutants::skip` "
                         "a source tells the tool to make no mutant of a function, and the count of what the "
                         "configuration leaves out does not see such a function. So the word is refused wherever "
                         "it stands in such a source, also in a comment. A mutant for which no test is asked is "
                         "named in %s, with its reason" % (shortly(marked), MUTANTS_SETTINGS))
        # What the configuration leaves out, before the hours of the run.
        left_out, listed = self.left_out(command)
        self.notes.append("left out by the configuration: %d" % left_out)
        # Every call of the tool builds in the folder of this gate, from nothing.
        build = self.root.joinpath(*MUTANTS_BUILD.parts)
        self.env = dict(self.env, CARGO_TARGET_DIR=str(build), CARGO_BUILD_BUILD_DIR=str(build))
        emptied(build)
        outcome, report = self.guarded([*command, "--output", "target"], timing=False)
        count = mutants_found(outcome.output)
        self.notes.append("mutants found: %s" % ("not said" if count is None else count))
        paused = report is not None and report.paused > 0
        if outcome.status != 0 and not (paused and outcome.status == MUTANTS_OUT_OF_TIME and count is not None):
            raise Failed("cargo-mutants ended with status %d" % outcome.status)
        if count is None:
            raise Failed("cargo-mutants did not say how many mutants it found, so the run shows nothing")
        if count == 0:
            raise Failed("cargo-mutants found no mutant, so the run shows nothing")
        if count != listed:
            raise Failed("cargo-mutants found %d mutants in its run, and its list before the run named %d: "
                         "the tree or the configuration changed on the way" % (count, listed))
        if outcome.status == 0:
            return
        # The guard held the run still, and the clock of the tool went on: a mutant that was in work
        # then can be named as out of time although a test catches it. Only those mutants are in
        # doubt, and they are judged again.
        lists = mutant_lists(self.root / "target" / "mutants.out", count)
        doubted = lists["timeout"]
        if lists["missed"] or not doubted:
            raise Failed("cargo-mutants ended with status %d%s" % (outcome.status, (
                ". The guard paused the run. Out of time, and not judged again because others were "
                "missed: %d" % len(doubted)) if doubted else ""))
        self.notes.append("out of time in a run that the guard paused, and judged again: %d" % len(doubted))
        # The limit of the first run, for the runs that judge again: the tool sets its limit from the
        # time of the tests without a mutant, and a run of few mutants runs the tests of fewer packages.
        limit = time_limit(outcome.output)
        if limit is None:
            raise Failed("cargo-mutants did not say the time limit that it set, so a run that judges again "
                         "would not have the limit of this one")
        for attempt in range(1, JUDGED_AGAIN + 1):
            say("the guard paused the run. Judged again, in a run of their own:")
            for name in doubted:
                say("  %s" % name)
            # The tool makes the folder of its record, and not the folder that this one is in.
            folder = again / str(attempt)
            try:
                folder.mkdir(parents=True)
            except OSError as error:
                raise Failed("%s is not made: %s" % (folder, error))
            # From nothing again: the build that the run before left is that of its last mutant.
            emptied(build)
            outcome, report = self.guarded(
                [*command, "--output", folder.relative_to(self.root).as_posix(),
                 "--minimum-test-timeout", limit,
                 *sum((["--re", exactly(name)] for name in doubted), [])], timing=False)
            if outcome.status not in (0, MUTANTS_MISSED, MUTANTS_OUT_OF_TIME):
                raise Failed("cargo-mutants ended with status %d" % outcome.status)
            lists = mutant_lists(folder / "mutants.out", mutants_found(outcome.output))
            # The tool selects some mutants whatever names it is given. What it says of one that
            # was not asked for counts like the rest: more that is judged hides nothing.
            judged = set(sum(lists.values(), []))
            left_out = [name for name in doubted if name not in judged]
            if left_out:
                raise Failed("cargo-mutants was asked to judge again, and did not judge: %s" % shortly(left_out))
            expected = (MUTANTS_OUT_OF_TIME if lists["timeout"] else MUTANTS_MISSED if lists["missed"] else 0)
            if outcome.status != expected:
                raise Failed("cargo-mutants ended with status %d, and its lists say otherwise" % outcome.status)
            if lists["missed"]:
                raise Failed("missed, in a run that judged again: %s" % shortly(lists["missed"]))
            unbuilt = [name for name in lists["unviable"] if name in doubted]
            if unbuilt:
                raise Failed("not built where it was judged again, though the run before built it, so no test "
                             "judged it: %s" % shortly(unbuilt))
            if not lists["timeout"]:
                return
            if not (report is not None and report.paused > 0):
                raise Failed("out of time in a run that the guard did not pause: %s" % shortly(lists["timeout"]))
            doubted = lists["timeout"]
        raise Failed("not judged: out of time in each of %d runs that judged again, and the guard paused each. "
                     "Run the gate again when the machine is cooler: %s" % (JUDGED_AGAIN, shortly(doubted)))

    def list_of_the_tool(self, asked):
        """What the tool writes to standard output where it is asked for a list. It builds nothing for one."""
        say("$ %s" % shlex.join(asked))
        try:
            # What it writes to standard error is kept apart: the list is what it writes to standard output.
            done = subprocess.run(asked, env=self.env, cwd=str(self.root), stdin=subprocess.DEVNULL,
                                  capture_output=True, text=True, encoding="utf-8")
        except (OSError, ValueError) as error:
            raise Failed("the list of cargo-mutants is not had: %s" % error)
        if done.returncode != 0:
            raise Failed("cargo-mutants ended with status %d where it was asked for a list: %s"
                         % (done.returncode, done.stderr.strip()))
        return done.stdout

    def mutant_names(self, command, configured):
        """The names of the mutants that the tool lists, with the configuration of the repository or without."""
        return listed_mutants(self.list_of_the_tool(
            [*command, "--list", "--json", *([] if configured else ["--no-config"])]))

    def mutated_files(self, command):
        """The sources that the tool mutates, as it names them itself: without the configuration, which can
        leave a file out. A source that an attribute places outside its crate, or under another name, is among
        them, and a source that the tool does not reach is not."""
        return listed_files(self.list_of_the_tool([*command, "--list-files", "--json", "--no-config"]))

    def left_out(self, command):
        """How many mutants the configuration leaves out, and how many the tool lists with it.

        Fails where the number is not the one that the configuration states. The names are
        printed then: the count says how many are left out, and not which.
        """
        with_it = self.mutant_names(command, True)
        without = self.mutant_names(command, False)
        added = sorted(set(with_it) - set(without))
        if added:
            raise Failed("with its configuration cargo-mutants lists a mutant that it does not list without: %s"
                         % shortly(added))
        left = sorted(set(without) - set(with_it))
        stated = stated_left_out(self.root)
        if len(left) != (stated or 0):
            for name in left:
                say("left out           %s" % name)
            if stated is None:
                raise Failed("%d mutants are left out, and there is no %s that names them with their reasons"
                             % (len(left), MUTANTS_SETTINGS))
            raise Failed("%s leaves out %d mutants, and states %d. Its patterns name no line of code: one of "
                         "them meets a mutant that was not examined, or no longer meets its own. The names "
                         "are above. Each that is left out has its reason in that file, and the number there "
                         "changes with the patterns" % (MUTANTS_SETTINGS, len(left), stated))
        return len(left), len(with_it)

    def miri(self):
        self.use_nightly()
        pinned = self.root.joinpath(*PINNED_FOLDER.parts)
        files = [p for p in pinned.rglob("*") if p.is_file()] if pinned.is_dir() else []
        env = dict(self.env, RUSTFLAGS=MIRI_FLAGS)
        failures = []
        if not self.ci and self.caller.get(heavy.UNDER_GUARD) != "1":
            say("gate miri: this gate is a heavy run, and it was started without the guard: it takes half the "
                "cores at the usual priority, whatever the temperature. On a developer's machine it is started "
                "as `python3 tools/heavy.py -- python3 tools/gate.py miri%s`"
                % ("" if self.targets == MIRI_TARGETS else " --target=%s" % self.targets[0]))
        over = []      # the marks that were passed, which are compared with --ci alone
        try:
            for target in self.targets:
                base = ["cargo", "miri", "test", "--locked", "--target", target]
                passed = ignored = 0
                began, times = self.clock(), []
                try:
                    for package in CHECKED_CRATES:
                        programs = self.test_programs(package)
                        if not programs:
                            # Its library is a test program, with or without a test in it.
                            raise Failed("the package %s has no test program, so nothing of it would run" % package)
                        for program in programs:
                            counted = self.each_in_a_process([*base, "-p", package, *program], env, failures,
                                                             times=times)
                            passed, ignored = passed + counted[0], ignored + counted[1]
                    # The examples of the documentation, which are small, in one call. Those of gefe are
                    # whole searches, and run on the three platforms without the interpreter.
                    asked = self.run([*base, "--doc", *sum((["-p", name] for name in CORE_CRATES), [])], env=env,
                                     what="the examples of the documentation under the interpreter for %s" % target)
                    examples = examples_passed(asked.output, CORE_CRATES)
                    if examples is None:
                        raise Failed("the examples of the documentation did not all run for %s: a heading "
                                     "`Doc-tests` with a result that says ok is expected for each of %s"
                                     % (target, ", ".join(CORE_CRATES)))
                    ran = left_out = 0
                    for program in self.test_programs("joint-tests"):
                        counted = self.each_in_a_process([*base, "-p", "joint-tests", *program], env, failures,
                                                         only=is_pinned_run, times=times)
                        ran, left_out = ran + counted[0], left_out + counted[1]
                    self.notes.append("%s: %d tests passed, %d ignored, %d examples, %d pinned runs, "
                                      "%d pinned runs ignored" % (target, passed, ignored, examples, ran, left_out))
                    if not failures:
                        pinned_runs(ran, left_out, len(files), target)
                finally:
                    over += self.timed(target, self.clock() - began, times)
        except Failed as failed:
            if failures or over:
                raise Failed("%s; and before that, %s" % (failed, unmet(failures, over)))
            raise
        finally:
            # What the system reports for a call that was waited for: the largest of its processes, which
            # is the interpreter, and no sum. It is no number of the addresses of the program in it.
            self.notes.append("the largest resident memory of one process of a test: %d MiB"
                              % (self.largest // 2 ** 20))
        if failures or over:
            raise Failed(unmet(failures, over))

    def timed(self, target, seconds, times):
        """Name the two times of one target in the last line, and return the marks that are passed.

        `seconds` is the time of the run for the target, and `times` holds, for each test that ran in a
        process of its own, its seconds and its name. Both are times by the clock on the wall, as the
        machine took them. A mark is compared with `--ci` alone.
        """
        self.notes.append("the run for %s took %.1f s" % (target, seconds))
        if times:
            self.notes.append("the longest test took %.1f s, %s" % max(times))
        else:
            self.notes.append("no test was timed for %s" % target)
        if not self.ci:
            return []
        over = []
        if seconds > MIRI_RUN_MARK_SECONDS:
            over.append("the run for %s took %.1f s, above its mark of %d minutes"
                        % (target, seconds, MIRI_RUN_MARK_SECONDS // 60))
        above = ["%s at %.1f s" % (name, took) for took, name in times if took > MIRI_TEST_MARK_SECONDS]
        if above:
            over.append("above the mark of %d minutes for one test: %d, %s"
                        % (MIRI_TEST_MARK_SECONDS // 60, len(above), shortly(above)))
        return over

    def quietly(self, command, env, *, started=None):
        """Run a command whose output is read here and shown only where it failed."""
        try:
            return child.run(command, env=env, cwd=self.root, capture=True, echo=False, started=started)
        except OSError as error:
            raise Failed("%s cannot be started: %s" % (command[0], error))

    def alone(self, program, name):
        """The command that runs one test as the gate ran it, for one who repeats it by hand."""
        words = list(program)
        if words[:1] == ["cargo"]:
            words[:1] = ["cargo", "+%s" % self.versions["nightly"]]
        return "RUSTFLAGS='%s' %s -- --exact '%s'" % (MIRI_FLAGS, " ".join(words), name)

    def listed(self, command, env, what, *, built=True):
        """The names that a test program lists, where its own count agrees with them.

        `built` says whether this call may build: the first list call of a
        program does, and the second finds it built.
        """
        asked = self.run(command, env=env, what=what)
        if not built and built_again(asked.output):
            raise Failed("%s built something again: a source or a setting changed during the run" % what)
        names = listed_tests(asked.output)
        if names is None:
            raise Failed("%s was not understood: the names of the tests and the line that counts them "
                         "do not agree" % what)
        return names

    def each_in_a_process(self, program, env, failures, only=None, times=None):
        """Run each test of one test program in a process of its own.

        `program` is the call of cargo that selects the program, and `only`
        says which of its tests are meant, where not all are. Returns how
        many tests passed and how many are ignored, adds each test that
        did not pass to `failures`, and the time and the name of each that
        ran to `times`, where that is given. Several run at a time: half the
        cores of a developer's machine, and all of them with --ci. This method
        lowers no priority and watches no temperature: on a developer's machine
        the whole gate is started through the guard (RFC 001, "Gates").

        The list call builds the program. A call for one test that builds
        anything fails: the tree or a setting changed during the run.

        A request to end this script ends every test that runs, and starts
        no further one. A test that has not ended after its hour is ended
        and counts as failed; the hour is counted by `Awake`.
        """
        what = " ".join(program[program.index("--target") + 1:])
        # The first call builds the program, and shows that.
        names = self.listed([*program, "--", "--list"], env, "the list of the tests of %s" % what)
        ignored = self.listed([*program, "--", "--list", "--ignored"], env,
                              "the list of the ignored tests of %s" % what, built=False)
        unknown = sorted(set(ignored) - set(names))
        if unknown:
            raise Failed("%s lists a test as ignored that it does not list: %s" % (what, unknown[0]))
        if only is not None:
            names, ignored = [n for n in names if only(n)], [n for n in ignored if only(n)]
        for name in ignored:
            say("ignored            %s" % name)
        names = [name for name in names if name not in set(ignored)]
        jobs = (os.cpu_count() or 1) if self.ci else heavy.jobs()
        # `running` holds, for each process of a test, the seconds awake at which it started;
        # `late` holds those that were ended because their hour was over.
        running, late, lock, ending = {}, set(), threading.Lock(), threading.Event()
        awake = Awake()

        def one(name):
            mine = []

            def started(process):
                with lock:
                    running[process] = awake.look()
                    mine.append(process)
                if ending.is_set():
                    child.end(process)
            if ending.is_set():
                return None
            try:
                outcome = self.quietly([*program, "--", "--exact", name], env, started=started)
            finally:
                with lock:
                    for process in mine:
                        running.pop(process, None)
            with lock:
                return outcome, any(process in late for process in mine)
        passed = 0
        pool = concurrent.futures.ThreadPoolExecutor(max_workers=jobs)
        waiting = {}
        try:
            waiting = {pool.submit(one, name): name for name in names}
            while waiting:
                # A wait that returns, so that a request to end this script is seen here.
                done, _ = concurrent.futures.wait(waiting, timeout=MIRI_WAIT_SECONDS,
                                                  return_when=concurrent.futures.FIRST_COMPLETED)
                with lock:
                    now = awake.look()
                    over = [process for process, since in running.items() if now - since >= MIRI_TEST_SECONDS]
                    late.update(over)
                # At every look again, until its worker has seen its end: ending one that has ended does nothing.
                for process in over:
                    child.end(process)
                for future in done:
                    name, (outcome, ended) = waiting.pop(future), future.result()
                    self.largest = max(self.largest, outcome.peak or 0)
                    if times is not None:
                        times.append((outcome.seconds, "%s (%s)" % (name, what)))
                    if outcome.status == 0 and not ended and not built_again(outcome.output) \
                            and one_test_passed(outcome.output, name):
                        passed += 1
                        say("ok       %7.1f s  %s" % (outcome.seconds, name))
                        continue
                    if ended:
                        failures.append("%s (%s), ended after %d minutes" % (name, what, MIRI_TEST_SECONDS // 60))
                        say("ENDED    %7.1f s  %s, which did not end by itself:" % (outcome.seconds, name))
                    elif built_again(outcome.output):
                        failures.append("%s (%s), built again during the run" % (name, what))
                        say("BUILT    %7.1f s  %s, for which something was built again: a source or a setting "
                            "changed during the run:" % (outcome.seconds, name))
                    else:
                        failures.append("%s (%s)" % (name, what))
                        say("FAILED   %7.1f s  %s, with status %d:" % (outcome.seconds, name, outcome.status))
                    say(outcome.output)
                    say("to run it alone: %s" % self.alone(program, name))
        except BaseException:
            ending.set()
            for future in waiting:
                future.cancel()
            with lock:
                left = list(running)
            for process in left:
                child.end(process)
            raise
        finally:
            pool.shutdown(wait=True)
        return passed, len(ignored)

    def latest(self):
        self.use_latest()
        self.cargo("test", "--locked", "--workspace", what="the tests")
        self.notes.append("a notice, and no gate")

    # -- the gate before a push ---------------------------------------------

    def git(self, *arguments):
        done = subprocess.run([*GIT, "-C", str(self.root), *arguments], capture_output=True, text=True,
                              encoding="utf-8", errors="surrogateescape", env=passed_on(self.caller))
        if done.returncode != 0:
            raise Failed("git %s failed: %s" % (" ".join(arguments), done.stderr.strip()))
        return done.stdout

    def plan(self, pushed=None):
        """What the gate before a push runs: a list of (gate, packages or None).

        Raises Refused for a tree with changes that are not committed, and for
        a push of another commit than the one that is checked out.
        """
        self.use_stable()
        other = other_than_the_commit(self.root, passed_on(self.caller))
        if other and isinstance(other[0], NotCompared):
            raise Refused("REFUSED: %s, so nothing shows that what would pass is what would be pushed" % other[0])
        if other:
            raise Refused("REFUSED: the tree holds changes that are not committed, so what would pass is not "
                          "what would be pushed: %s" % shortly(other))
        head = self.head = self.git("rev-parse", "HEAD").strip()
        for name in pushed or []:
            # A tag with a message is an object of its own: what counts is the commit that it names.
            commit = self.git("rev-parse", "--verify", name + "^{commit}").strip()
            if commit != head:
                raise Refused("REFUSED: the push sends commit %s, and commit %s is checked out. The gates "
                              "check what is checked out" % (commit[:12], head[:12]))
        packages = self.packages()
        known = subprocess.run([*GIT, "-C", str(self.root), "rev-parse", "--verify", "--quiet",
                                REMOTE_MAIN + "^{commit}"], capture_output=True, text=True,
                               env=passed_on(self.caller))
        if known.returncode != 0:
            say("gate %s: %s is not known here, so every package counts as changed" % (self.name, REMOTE_MAIN))
            paths = None
        else:
            # Without the pairing of renames: a file that moved out of a package changed that
            # package, and the pairing would name the new place only. With the names as they
            # are: in lines, git writes a name with a letter outside ASCII in another form.
            paths = [p for p in self.git("diff-tree", "-r", "--name-only", "--no-renames", "-z", REMOTE_MAIN,
                                         "HEAD").split("\0") if p]
        changed, manifests = changed_packages(paths, packages)
        plan = [("fmt", None), ("rules", None), ("docs", None)]
        if changed:
            ordered = sorted(changed)
            plan += [("lint", ordered), ("test", ordered)]
            if any(name in CORE_CRATES for name in changed):
                plan.append(("nostd", None))
        if manifests:
            plan.append(("deny", None))
        return plan

    def prepush(self, pushed=None):
        plan = self.plan(pushed)
        say("gate %s: runs %s" % (self.name, ", ".join(
            name if packages is None else "%s (%s)" % (name, " ".join(packages)) for name, packages in plan)))
        for name, packages in plan:
            part = Gate(name, root=self.root, ci=self.ci, offline=self.offline, caller=self.caller)
            status = part.call(packages=packages)
            if status != 0:
                raise Failed("the gate %s did not pass" % name)
        # The gates ran for minutes. What they checked has to be what is there now.
        other = other_than_the_commit(self.root, passed_on(self.caller))
        if other and isinstance(other[0], NotCompared):
            raise Failed("after the gates ran, %s, so nothing shows that what passed is what would be pushed"
                         % other[0])
        if other:
            raise Failed("the tree changed while the gates ran, so what passed is not what would be pushed: %s"
                         % shortly(other))
        head = self.git("rev-parse", "HEAD").strip()
        if head != self.head:
            raise Failed("commit %s was checked out when the gates began, and commit %s is now, so what passed "
                         "is not what would be pushed" % (self.head[:12], head[:12]))
        self.notes.append("ran " + ", ".join(name for name, _ in plan))

    # -- one call -----------------------------------------------------------

    def call(self, *, packages=None, fresh=False, pushed=None):
        """Run the gate, print its last line, and return its status."""
        try:
            if self.name in ("lint",):
                self.lint(packages)
            elif self.name == "test":
                self.test(packages, fresh)
            elif self.name == "prepush":
                self.prepush(pushed)
            else:
                getattr(self, self.name)()
        except Refused as refused:
            say("gate %s: %s" % (self.name, refused))
            say(self.last_line("FAILED"))
            return 2
        except Failed as failed:
            say("gate %s: %s" % (self.name, failed))
            say(self.last_line("FAILED"))
            return 1
        say(self.last_line("PASSED"))
        return 0


def fresh_marker_ran(output):
    """Whether the output of the test harness shows that the marker of the fresh pass ran, alone."""
    return (re.search(r"^test %s \.\.\. ok$" % re.escape(FRESH_MARKER), output, re.M) is not None
            and re.search(r"^test result: ok\. 1 passed; 0 failed", output, re.M) is not None)


def pinned_runs(ran, ignored, files, target):
    """Fails where a pinned run is ignored under the interpreter, or fewer passed than there are pinned files.

    A pinned run is made small enough for the interpreter, and is not left out there; and each
    pinned file is the file of a run of its own.
    """
    if ignored:
        raise Failed("%d pinned runs are ignored under the interpreter for %s, which are tests of `%s`: a "
                     "pinned run is made small enough for the interpreter, and is not left out there"
                     % (ignored, target, PINNED_MODULE))
    if ran < files:
        raise Failed("%s holds %d pinned files, and %d tests of `%s` passed under the interpreter for %s"
                     % (PINNED_FOLDER, files, ran, PINNED_MODULE, target))
    return ran


def stress_line(output, name):
    """Whether a stress run wrote its line: the one line that begins with `stress `, for the ceiling `name`."""
    wanted = re.compile(r"stress %s: the ceiling [0-9]+, %d generations completed, [0-9]+ evaluations, "
                        r"genotype length [0-9]+, objectives [0-9]+" % (re.escape(name), STRESS_GENERATIONS))
    lines = [line for line in (output or "").split("\n") if line.startswith("stress ")]
    return len(lines) == 1 and wanted.fullmatch(lines[0].rstrip("\r")) is not None


class Awake:
    """The seconds in which this script ran, as far as it can tell.

    On a developer's machine the guard holds the gate and all that it
    started while the machine is hot, often for longer than it lets them
    run. The clock goes on meanwhile, and a limit by the clock would end a
    test that did nothing wrong. So a stretch between two looks counts for
    at most `MIRI_LOOK_SECONDS`. Whoever looks more often than that while
    it runs counts the time in which it ran, and each time in which it was
    held counts as one such stretch.

    It errs both ways, by little. Each hold counts for one stretch in which
    nothing ran, so a test that was held often has less than its hour of
    running: by `MIRI_LOOK_SECONDS` at most for each hold. And a machine so busy
    that this script does not come to look for that long gives a test more
    than its hour. It never runs faster than the clock: no test is ended
    before its hour by the clock.
    """

    def __init__(self, clock=time.monotonic):
        self.clock = clock
        self.last = clock()
        self.seconds = 0.0

    def look(self):
        now = self.clock()
        self.seconds += min(now - self.last, MIRI_LOOK_SECONDS)
        self.last = now
        return self.seconds


def did_not_pass(failures):
    """The tests that did not pass under the interpreter, as the last message of the gate names them."""
    return ("%d tests did not pass under the interpreter, each in a process of its own: %s%s"
            % (len(failures), "; ".join(failures[:5]), "; and more" if len(failures) > 5 else ""))


def unmet(failures, over):
    """What the gate `miri` did not hold, as its last message says it: the tests and the marks."""
    return "; ".join(([did_not_pass(failures)] if failures else []) + over)


def is_pinned_run(name):
    """Whether a test of the helper package is a pinned run: a test of a module `pinned`."""
    return PINNED_MODULE.rstrip(":") in name.split("::")[:-1]


LIBRARY_KINDS = {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}


def test_programs(workspace, package):
    """The test programs of a package of the workspace, each as the options of cargo that select it alone.

    They are what `cargo test` runs for the package: its library, its
    programs and its integration tests, where each is tested at all, and
    an example that its manifest marks as tested. An example is tested
    only where its manifest says so, and then its tests are tests of the
    package like any other (RFC 001, "Joint tests, and the example"). A
    tested target of another kind, such as a benchmark, is refused and
    not passed over.

    Two cases end loudly by themselves. A program, an integration test or
    a tested example that needs a feature which is off fails where it is
    selected by name, although `cargo test` would skip it. A target without the test harness knows no
    list, and is refused by the reading of its list.
    """
    members = set(workspace["workspace_members"])
    found = [one for one in workspace["packages"] if one["id"] in members and one["name"] == package]
    if len(found) != 1:
        raise Failed("the workspace has no package %s, so its tests cannot run" % package)
    programs = []
    for target in found[0]["targets"]:
        if "test" not in target:
            raise Failed("cargo does not say whether the target %s of %s is tested" % (target["name"], package))
        if not target["test"]:
            continue
        kinds = set(target["kind"])
        if kinds & LIBRARY_KINDS:
            programs.append(["--lib"])
        elif kinds == {"bin"}:
            programs.append(["--bin", target["name"]])
        elif kinds == {"test"}:
            programs.append(["--test", target["name"]])
        elif kinds == {"example"}:
            programs.append(["--example", target["name"]])
        else:
            raise Failed("the target %s of %s is tested, and of a kind that the interpreter gate does not "
                         "know: %s" % (target["name"], package, ", ".join(sorted(kinds))))
    return sorted(programs)


def listed_tests(output):
    """The names of the tests in what a test program lists, or None where the list is not understood.

    A list ends with a line that counts its tests. Where that line is
    missing, or counts another number than the names that were read, the
    form of the list is not the one that is read here, and a program with
    tests would look like one without.
    """
    ending = ": test"
    names = [line[:-len(ending)] for line in output.splitlines() if line.endswith(ending)]
    counted = re.findall(r"^(\d+) tests?, \d+ benchmarks?$", output, re.M)
    if len(counted) != 1 or int(counted[0]) != len(names) or "" in names:
        return None
    return names


def one_test_passed(output, name):
    """Whether what a test program wrote shows that the test `name` ran alone, and passed.

    The name is held by the start of its line, and the result by the result
    line. Under the interpreter the name is written before the test runs, so
    whatever the test or the interpreter writes stands between the name and
    the word `ok`. A test that has to panic has a note after its name.
    """
    results = re.findall(r"^test result: (.*)$", output, re.M)
    named = re.findall(r"^test %s(?: - should panic)? \.\.\. " % re.escape(name), output, re.M)
    return (len(results) == 1
            and results[0].startswith("ok. 1 passed; 0 failed; 0 ignored;")
            and len(named) == 1)


def built_again(output):
    """Whether a call for one test built anything, by what cargo wrote.

    The list call before it has built the test program. A call that builds
    again found another source or another setting, and what it ran is not
    what the tests before it ran.
    """
    return re.search(r"^\s*Compiling ", output, re.M) is not None


def examples_passed(output, crates):
    """The number of examples of the documentation that passed, or None where not every crate ran its own.

    The status of the call says that nothing failed. It does not say that
    anything ran: for a target that is not the machine's own, the examples
    were skipped without a failure for a long time.
    """
    passed = {}
    crate = None
    for line in output.splitlines():
        heading = re.match(r"^\s*Doc-tests (\S+)$", line)
        if heading:
            crate = heading.group(1)
            passed.setdefault(crate, [])
            continue
        result = re.match(r"^test result: (\S+) (\d+) passed; (\d+) failed;", line)
        if result and crate is not None:
            if result.group(1) != "ok." or result.group(3) != "0":
                return None
            passed[crate].append(int(result.group(2)))
    if any(not passed.get(name.replace("-", "_")) for name in crates):
        return None
    return sum(sum(numbers) for numbers in passed.values())


def emptied(folder):
    """Remove a folder of the gate's own, with what it holds. A link is not followed: it fails."""
    if folder.is_symlink():
        raise Failed("%s is a link, and the gate does not follow it. Remove it" % folder)
    if folder.exists():
        try:
            shutil.rmtree(folder)
        except OSError as error:
            raise Failed("%s is not removed: %s" % (folder, error))


def marked_to_skip(root, files):
    """Where a source among `files` holds the word `mutants`: each place as `file:line`.

    `files` are named from the root, as the tool names them. A source that is not read fails: it is
    no source without the word.
    """
    found = []
    for name in files:
        path = pathlib.Path(root).joinpath(*pathlib.PurePosixPath(name).parts)
        try:
            text = path.read_bytes().decode("utf-8")
        except (OSError, ValueError) as error:
            raise Failed("%s, a source that cargo-mutants names, is not read: %s" % (name, error))
        found += ["%s:%d" % (name, text.count("\n", 0, one.start()) + 1) for one in MUTANTS_WORD.finditer(text)]
    return found


def listed_files(text):
    """The sources in what `cargo mutants --list-files --json` wrote, each once, in its order."""
    try:
        listed = json.loads(text)
    except ValueError as error:
        raise Failed("the list of the sources of cargo-mutants is not read: %s" % error)
    if not isinstance(listed, list) or not all(
            isinstance(one, dict) and isinstance(one.get("path"), str) and one["path"] for one in listed):
        raise Failed("the list of the sources of cargo-mutants is not a list of entries with a path")
    if not listed:
        raise Failed("cargo-mutants names no source that it mutates, so the run would show nothing")
    return list(dict.fromkeys(one["path"] for one in listed))


def listed_mutants(text):
    """The names of the mutants in what `cargo mutants --list --json` wrote, each once."""
    try:
        listed = json.loads(text)
    except ValueError as error:
        raise Failed("the list of the mutants of cargo-mutants is not read: %s" % error)
    if not isinstance(listed, list) or not all(isinstance(one, dict) and isinstance(one.get("name"), str)
                                               for one in listed):
        raise Failed("the list of the mutants of cargo-mutants is no list of mutants with a name each")
    names = [one["name"] for one in listed]
    seen, twice = set(), set()
    for name in names:
        (twice if name in seen else seen).add(name)
    if twice:
        # The count is a difference of two sets of names.
        raise Failed("the list of the mutants of cargo-mutants names a mutant twice: %s" % shortly(sorted(twice)))
    return names


def stated_left_out(root):
    """How many mutants the configuration of the tool says that its patterns leave out.

    None where the repository has no such file. A file that states no number, or two, fails.
    """
    path = pathlib.Path(root).joinpath(*MUTANTS_SETTINGS.parts)
    try:
        text = path.read_bytes().decode("utf-8")
    except FileNotFoundError:
        return None
    except (OSError, ValueError) as error:
        raise Failed("%s is not read: %s" % (MUTANTS_SETTINGS, error))
    stated = [found.group(1) for found in (MUTANTS_LEFT_OUT.fullmatch(line.rstrip("\r"))
                                           for line in text.split("\n")) if found]
    if len(stated) != 1:
        raise Failed("%s states %s how many mutants its patterns leave out: exactly one line of the form "
                     "`# Mutants left out: 69` is expected" % (MUTANTS_SETTINGS,
                                                              "in %d lines" % len(stated) if stated else "nowhere"))
    return int(stated[0])


def mutant_lists(folder, found):
    """The mutants of a run of cargo-mutants by their outcome, as the lists that it wrote name them.

    The lists have to name as many mutants as the tool said that it found: a list that is missing,
    or one that this script reads otherwise than the tool wrote it, fails here.
    """
    lists = {}
    for kind in MUTANT_LISTS:
        try:
            text = (pathlib.Path(folder) / ("%s.txt" % kind)).read_bytes().decode("utf-8")
        except (OSError, ValueError) as error:
            raise Failed("the list %s.txt of cargo-mutants in %s is not read: %s" % (kind, folder, error))
        # A name to a line, and each line ended: no other sign parts two names.
        lists[kind] = text.split("\n")[:-1] if text.endswith("\n") else text.split("\n") if text else []
    named = sum(len(names) for names in lists.values())
    if found is None or named != found:
        raise Failed("the lists of cargo-mutants in %s name %d mutants, and the tool %s"
                     % (folder, named, "did not say how many it found" if found is None
                        else "found %d" % found))
    return lists


def exactly(name):
    """The pattern that selects the mutant of this name and no other, for the option `--re` of cargo-mutants.

    Its patterns are those of the crate `regex`: each character that means something there gets a
    backslash, as the function `escape` of that crate does it.
    """
    return "^%s$" % "".join("\\" + c if c in "\\.+*?()|[]{}^$#&-~" else c for c in name)


def time_limit(output):
    """The time limit for the tests of a mutant, in seconds, as cargo-mutants says that it set it.

    None where it does not say. The tool says it in whole seconds, and has no setting of a fixed
    limit: it sets one from the time of the tests without a mutant.
    """
    said = re.search(r"Auto-set test timeout to (\d+(?:\.\d+)?)s\b", output)
    return said.group(1) if said else None


def mutants_found(output):
    """The number of mutants that cargo-mutants says it found, or None where it does not say."""
    found = re.search(r"^Found (\d+) mutants? to test", output, re.M)
    return int(found.group(1)) if found else None


def pushed_commits(lines):
    """The commits that a push sends, from what git gives its hook.

    Each line names one reference: local name, local commit, remote name,
    remote commit. A reference that is deleted has a local commit of zeros.
    A line of another form is a failure: the hook would check nothing.
    """
    found = []
    for line in lines:
        fields = line.split()
        if not fields:
            continue
        if len(fields) != 4:
            raise Failed("the hook was given a line that is not of git's form: %s" % line.strip())
        if set(fields[1]) != {"0"}:
            found.append(fields[1])
    return found


# A document changes no package: the gate `docs` reads it, and that gate always runs.
DOCUMENT_FOLDERS = ("docs", "rfcs")
DOCUMENT_FILES = ("LICENSE", "NOTICE")
MANIFESTS = ("Cargo.toml", "Cargo.lock", "deny.toml")


def is_document(path):
    parts = pathlib.PurePosixPath(path).parts
    if parts[0] in DOCUMENT_FOLDERS and len(parts) > 1:
        return True
    return len(parts) == 1 and (parts[0] in DOCUMENT_FILES or parts[0].endswith(".md"))


def changed_packages(paths, packages):
    """The packages that count as changed, and whether a manifest changed.

    paths     the files that differ, with `/` between their parts; None where that is not known
    packages  name -> (folder, the names of the packages that it depends on)

    A file inside a package changes that package. A document changes none. Any
    other file changes all of them: a manifest of the workspace, the lock file,
    a configuration file, anything under `tools/`. The packages that depend on
    a changed one count as changed.
    """
    if paths is None:
        return set(packages), True
    changed = set()
    manifests = False
    for path in paths:
        pure = pathlib.PurePosixPath(path)
        if pure.name in MANIFESTS:
            manifests = True
        owners = [name for name, (folder, _) in packages.items()
                  if pure.parts[:len(folder.parts)] == folder.parts]
        if owners:
            # The innermost folder owns the file.
            changed.add(max(owners, key=lambda name: len(packages[name][0].parts)))
        elif not is_document(path):
            return set(packages), manifests or any(pathlib.PurePosixPath(p).name in MANIFESTS for p in paths)
    grew = True
    while grew:
        grew = False
        for name, (_, needs) in packages.items():
            if name not in changed and needs & changed:
                changed.add(name)
                grew = True
    return changed, manifests


# The name under which rustup installs the newest stable compiler, for the
# notice `latest`. It is no version, and it stands here so that no workflow
# and no page has to write it.
NEWEST_STABLE = "stable"


def print_versions(root, name):
    values = read_versions(root)
    values["msrv"] = minimum_rust(root)
    values["latest"] = NEWEST_STABLE
    if name is None:
        for key in sorted(values):
            print("%s = %s" % (key, values[key]))
        return 0
    if name not in values:
        print("gate versions: tools/versions names no `%s`" % name, file=sys.stderr)
        return 2
    print(values[name])
    return 0


GATES = ("fmt", "lint", "test", "nostd", "msrv", "rules", "deny", "docs", "stress", "miri", "latest",
         "prepush", "mutants", "bench")


def main(arguments):
    parser = argparse.ArgumentParser(prog="gate.py", description="The gates of gefe.",
                                     epilog="See docs/src/project/development.md.")
    commands = parser.add_subparsers(dest="gate", required=True, metavar="GATE")
    for name in GATES:
        one = commands.add_parser(name)
        one.add_argument("--ci", action="store_true", help="a machine that runs nothing else: all cores, no guard")
        one.add_argument("--offline", action="store_true", help="nothing is fetched")
        if name == "test":
            one.add_argument("--fresh", action="store_true", help="the property tests take fresh seeds")
        if name == "miri":
            one.add_argument("--target", choices=MIRI_TARGETS, action="append",
                             help="this target alone. Without it: each of them, one after the other")
        if name == "prepush":
            one.add_argument("--hook", action="store_true",
                             help="called by the hook of git: reads what is pushed from standard input")
    versions = commands.add_parser("versions")
    versions.add_argument("name", nargs="?", help="print this one value")
    options = parser.parse_args(arguments)

    child.write_as_utf8()
    child.end_on_signals()
    try:
        if options.gate == "versions":
            return print_versions(ROOT, options.name)
        pushed = None
        if options.gate == "prepush" and options.hook:
            pushed = pushed_commits(sys.stdin)
        asked = getattr(options, "target", None)
        if asked and len(asked) > 1:
            # The last one would win in silence, and the other would not run.
            raise Failed("`--target` names one target. Without it, each of them runs")
        gate = Gate(options.gate, ci=options.ci, offline=options.offline,
                    targets=tuple(asked) if asked else MIRI_TARGETS)
    except Failed as failed:
        say("gate %s: %s" % (options.gate, failed))
        return 2
    try:
        return gate.call(fresh=getattr(options, "fresh", False), pushed=pushed)
    except child.Ended as ended:
        say("gate %s: ended by signal %d, and what it ran with it" % (options.gate, ended.number))
        say(gate.last_line("FAILED"))
        return 128 + ended.number


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
