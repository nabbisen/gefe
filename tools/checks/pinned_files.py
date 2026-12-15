"""The pinned files: a commit that changes one says so in the changelog.

A pinned file holds a result that gefe made once and that a test compares
from then on. A change to one is a change of results. The rule: a commit that
adds, changes or removes a file under `joint-tests/pinned/` adds a line to
`CHANGELOG.md` that names the file, in the same commit. The file is named by
its path under that folder, as a whole word: `onemax.txt` is not named by a
line about `onemax.txt.old` or about `another-onemax.txt`.

The check reads the history, so it holds on every machine and for every
commit, and not only for the commits of one push. A copy of the repository
without its whole history cannot be checked, and is refused.

git is asked by commands whose answer does not depend on what a machine has
set for colours, for the pairing of renames, for signatures or for a program
that compares, and the check compares the changelog of a commit with that of
its parent itself. With the commands that people use, a setting for colour
made a right commit look wrong, and a setting for renames hid a file that
moved.

The history is read as it is stored. A machine can keep an object in the
place of another one, and such an object is not read. A file of the
repository's own folder can give a commit other parents, and a copy with such
a file is refused: the history that would be read is not the one that a push
sends. The summary of the history that git keeps in a file beside the objects
is not asked: a damaged one gives a commit other parents without a word.

Standard library only.
"""
import collections
import pathlib
import re
import subprocess

from workspace import CheckError

FOLDER = "joint-tests/pinned"
CHANGELOG = "CHANGELOG.md"


def git(root, *args, input=None):
    done = subprocess.run(["git", "--no-replace-objects", "-c", "core.commitGraph=false", "-C", str(root), *args],
                          capture_output=True, text=True, encoding="utf-8", input=input)
    if done.returncode != 0:
        raise CheckError("git %s failed: %s" % (" ".join(args), done.stderr.strip()))
    return done.stdout


def text_at(root, tree, path):
    """The text of the file `path` in a commit or a tree, and nothing where it has no such file."""
    if not git(root, "ls-tree", "-z", "--name-only", tree, "--", path):
        return ""
    return git(root, "cat-file", "blob", "%s:%s" % (tree, path))


def names(line, path):
    """Whether a line of the changelog names the pinned file `path`, given under the folder."""
    # The name stands alone, or after the folder of the pinned files: a line about
    # `other/onemax.txt` does not name `onemax.txt`.
    return re.search(r"(?<![A-Za-z0-9_./-])(?:%s/)?%s(?![A-Za-z0-9_/-]|\.[A-Za-z0-9])"
                     % (re.escape(FOLDER), re.escape(path)), line) is not None


def problems(root):
    root = pathlib.Path(root)
    if git(root, "rev-parse", "--is-shallow-repository").strip() != "false":
        return ["the repository does not hold its whole history, so the commits that changed a pinned file "
                "cannot be read"]
    # Parents that a file of this copy gives a commit, in the place of those that are stored.
    other_parents = root / git(root, "rev-parse", "--git-path", "info/grafts").strip()
    try:
        given = other_parents.is_file() and other_parents.read_bytes().strip()
    except OSError:
        # A file that is there and cannot be read is taken as one that gives parents.
        given = True
    if given:
        return ["%s gives commits other parents than those that are stored, so the history that would be read "
                "is not the one that a push sends. Remove the file" % other_parents]
    if not git(root, "rev-list", "--max-count=1", "--all").strip():
        return []
    found = []
    # git is asked by commands that take no colour, no signature, no pairing of renames and
    # no program of the machine that shows a difference.
    # A merge is read as one change against its first parent. A file that moved is one that
    # was removed and one that was added, and the changelog names both.
    nothing = git(root, "hash-object", "-t", "tree", "--stdin", input="").strip()
    commits = git(root, "rev-list", "--first-parent", "HEAD", "--", FOLDER).split()
    for commit in commits:
        parents = git(root, "rev-list", "--parents", "--max-count=1", commit).split()[1:]
        before = parents[0] if parents else nothing
        changed = [path for path in git(root, "diff-tree", "-r", "-z", "--name-only", "--no-renames",
                                        before, commit, "--", FOLDER).split("\0") if path]
        # A line that the newer changelog holds more often than the older one is a line that was added.
        older = collections.Counter(text_at(root, before, CHANGELOG).splitlines())
        newer = collections.Counter(text_at(root, commit, CHANGELOG).splitlines())
        added = [line for line in newer if newer[line] > older[line]]
        for path in changed:
            name = pathlib.PurePosixPath(path).relative_to(FOLDER).as_posix()
            if not any(names(line, name) for line in added):
                found.append("commit %s changes %s, and adds no line to %s that names `%s`"
                             % (commit[:12], path, CHANGELOG, name))
    return found
