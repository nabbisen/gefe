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
    tracked = subprocess.run(["git", "-C", str(root), "ls-files", "--error-unmatch", "Cargo.lock"],
                             capture_output=True, text=True)
    if tracked.returncode != 0:
        found.append("Cargo.lock is not committed")
    else:
        changed = subprocess.run(["git", "-C", str(root), "status", "--porcelain", "--", "Cargo.lock"],
                                 capture_output=True, text=True)
        if changed.stdout.strip():
            found.append("Cargo.lock differs from the commit: %s" % changed.stdout.strip())
    return found
