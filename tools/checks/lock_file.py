"""The lock file: it is committed, it agrees with the manifests, and a build
does not change it (ADR-0030, rule 2).

Standard library only.
"""
import pathlib
import subprocess

from workspace import CheckError, cargo


def problems(root):
    root = pathlib.Path(root)
    lock = root / "Cargo.lock"
    if lock.is_symlink():
        return ["Cargo.lock is a link, and the commit holds a file"]
    if not lock.is_file():
        return ["Cargo.lock is missing"]
    found = []
    before = lock.read_bytes()
    try:
        # With `--locked`, Cargo fails when the lock file would have to change.
        # Whether Cargo may fetch is the caller's to say: `gate.py --offline`
        # sets it for everything that a gate runs. A machine that has not
        # fetched the crates of the lock file yet could otherwise not check.
        cargo(root, "metadata", "--format-version", "1", "--locked")
    except CheckError as error:
        found.append("Cargo.lock does not agree with the manifests, or the crates that it names could not "
                     "be read: %s" % " ".join(line.strip() for line in str(error).splitlines()[1:]))
    if lock.read_bytes() != before:
        found.append("Cargo.lock was changed by reading the workspace")
    # The file is compared here with what the commit holds, as it is stored. git is not asked
    # for a status: a mark on the file, or a setting of a machine, keeps a change out of one.
    stored = subprocess.run(["git", "--no-replace-objects", "-C", str(root), "cat-file", "blob", "HEAD:./Cargo.lock"],
                            capture_output=True)
    if stored.returncode != 0:
        found.append("Cargo.lock is not committed")
    elif stored.stdout != before:
        found.append("Cargo.lock differs from the commit")
    return found
