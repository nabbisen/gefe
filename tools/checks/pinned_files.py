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

Standard library only.
"""
import pathlib
import re
import subprocess

from workspace import CheckError

FOLDER = "joint-tests/pinned"
CHANGELOG = "CHANGELOG.md"


def git(root, *args):
    done = subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        raise CheckError("git %s failed: %s" % (" ".join(args), done.stderr.strip()))
    return done.stdout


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
    if not git(root, "rev-list", "--max-count=1", "--all").strip():
        return []
    found = []
    # `-m` and `--first-parent` read a merge as one change against its first parent.
    # Without the pairing of renames, which a setting of the machine can switch on or off: a file
    # that moved is one that was removed and one that was added, and the changelog names both.
    commits = git(root, "log", "--first-parent", "-m", "--no-renames", "--format=%H", "--", FOLDER).split()
    for commit in commits:
        changed = [line for line in git(root, "show", "--first-parent", "-m", "--no-renames", "--format=",
                                        "--name-only", commit, "--", FOLDER).splitlines() if line.strip()]
        patch = git(root, "show", "--first-parent", "-m", "--format=", "--unified=0", commit, "--", CHANGELOG)
        added = [line[1:] for line in patch.splitlines() if line.startswith("+") and not line.startswith("+++")]
        for path in changed:
            name = pathlib.PurePosixPath(path).relative_to(FOLDER).as_posix()
            if not any(names(line, name) for line in added):
                found.append("commit %s changes %s, and adds no line to %s that names `%s`"
                             % (commit[:12], path, CHANGELOG, name))
    return found
