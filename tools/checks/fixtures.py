"""Fixtures for the self-tests of the checks: small workspaces and repositories.

A self-test starts from a workspace that every check accepts, changes one
thing, and holds that the check refuses it for that reason. A check that
never fails proves nothing.

Everything is written into a temporary folder that the test removes.

Standard library only.
"""
import copy
import pathlib
import subprocess

VERSION = "0.1.0-dev"

# A small picture of the real workspace, with the edges that ADR-0002 allows.
BASE = {
    "gefe-math": {"folder": "crates/gefe-math"},
    "gefe-core": {"folder": "crates/gefe-core", "dependencies": ["gefe-math"]},
    "gefe-engine": {"folder": "crates/gefe-engine", "dependencies": ["gefe-core"]},
    "gefe-ga": {"folder": "crates/gefe-ga", "dependencies": ["gefe-core"]},
    "gefe": {"folder": "crates/gefe", "dependencies": ["gefe-math", "gefe-core", "gefe-engine", "gefe-ga"]},
    "joint-tests": {"folder": "joint-tests", "dependencies": ["gefe-core", "gefe-engine", "gefe-ga"]},
    "benches": {"folder": "benches", "dependencies": ["gefe-math"]},
}

SECTIONS = ("dependencies", "dev-dependencies", "build-dependencies")


def base():
    """A copy of the accepted workspace, for a test to change."""
    return copy.deepcopy(BASE)


def edge(name, packages, here):
    """A dependency line: by path and exact version for a package of the workspace, as written otherwise."""
    if "=" in name:
        return name
    back = "/".join([".."] * len(pathlib.PurePosixPath(here).parts))
    return '%s = { path = "%s/%s", version = "=%s" }' % (name, back, packages[name]["folder"], VERSION)


def write(root, packages, *, members=None):
    """Write the workspace `packages` into `root`."""
    root = pathlib.Path(root)
    root.mkdir(parents=True, exist_ok=True)
    names = sorted(packages) if members is None else members
    lines = ["[workspace]", 'resolver = "3"',
             "members = [%s]" % ", ".join('"%s"' % packages[n]["folder"] for n in names), "",
             "[workspace.package]", 'version = "%s"' % VERSION, 'edition = "2024"', 'rust-version = "1.89"',
             'license = "Apache-2.0"', "publish = false", "",
             "[workspace.lints.rust]", 'unsafe_code = "forbid"', ""]
    (root / "Cargo.toml").write_text("\n".join(lines), encoding="utf-8")
    for name, package in packages.items():
        folder = root / package["folder"]
        (folder / "src").mkdir(parents=True, exist_ok=True)
        text = ["[package]", 'name = "%s"' % name]
        for key in ("version", "edition", "rust-version"):
            text.append(package.get(key, "%s.workspace = true" % key))
        text.append("license.workspace = true")
        if package.get("publish", True):
            text.append("publish.workspace = true")
        if package.get("build_script"):
            text.append('build = "build.rs"')
            (folder / "build.rs").write_text("fn main() {}\n", encoding="utf-8")
        text.append("")
        if package.get("proc_macro"):
            text += ["[lib]", "proc-macro = true", ""]
        if package.get("features"):
            text += ["[features]", package["features"], ""]
        for section in SECTIONS:
            if package.get(section):
                text.append("[%s]" % section)
                text += [edge(d, packages, package["folder"]) for d in package[section]]
                text.append("")
        if package.get("lints", True):
            text += ["[lints]", "workspace = true", ""]
        text.append(package.get("extra", ""))
        (folder / "Cargo.toml").write_text("\n".join(text), encoding="utf-8")
        (folder / "src" / "lib.rs").write_text("//! A fixture.\n", encoding="utf-8")
    return root


def git(root, *arguments):
    """Run git in a fixture, as an author that names nobody."""
    done = subprocess.run(["git", "-C", str(root), "-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid",
                           "-c", "commit.gpgsign=false", "-c", "core.hooksPath=", "-c", "init.defaultBranch=main",
                           # A fixture has no rule for the ends of lines, and a machine may have one.
                           "-c", "core.autocrlf=false",
                           *arguments], capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        raise AssertionError("git %s failed in a fixture: %s" % (" ".join(arguments), done.stderr))
    return done.stdout


def repository(root):
    pathlib.Path(root).mkdir(parents=True, exist_ok=True)
    git(root, "init", "--quiet")
    # A machine may keep a list of ignored files for all of its repositories. A fixture takes
    # none of it: what is ignored in a fixture is what the fixture says.
    no_list(root).write_bytes(b"")
    git(root, "config", "core.excludesFile", str(no_list(root)))
    return root


def no_list(root):
    """The file that holds nothing, which a fixture names in the place of the machine's list of ignored files."""
    return pathlib.Path(root).resolve() / ".git" / "no-list-of-ignored-files"


def commit(root, message):
    git(root, "add", "--all")
    git(root, "commit", "--quiet", "--allow-empty", "-m", message)
    return git(root, "rev-parse", "HEAD").strip()


def lock(root):
    """Write the lock file of a fixture, without a network."""
    done = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=str(root), capture_output=True, text=True)
    if done.returncode != 0:
        raise AssertionError("the lock file of a fixture could not be written: %s" % done.stderr)


def name_in_the_summary(root, commit, *, tree=None, no_parent=False):
    """Write git's summary of the history, and change in it what it says of one commit.

    The summary is a file that git keeps beside the objects, to read a history
    faster. Here it gets another tree for the commit, or no first parent: what
    a damaged file would say. The objects stay as they are.
    """
    git(root, "-c", "core.commitGraph=true", "commit-graph", "write", "--reachable")
    summary = pathlib.Path(root) / ".git" / "objects" / "info" / "commit-graph"
    held = bytearray(summary.read_bytes())
    name = bytes.fromhex(commit)
    # The file: eight bytes, then a table of its parts, each with four letters and its place.
    assert bytes(held[:4]) == b"CGPH", "another form of the summary"
    parts = {bytes(held[at:at + 4]): int.from_bytes(held[at + 4:at + 12], "big")
             for at in range(8, 8 + 12 * held[6], 12)}
    # The part of the names holds the commits in their order, and the part of the facts holds
    # for each, in that order: its tree, its first parent, its second parent, eight bytes.
    count = (parts[b"CDAT"] - parts[b"OIDL"]) // len(name)
    listed = [bytes(held[parts[b"OIDL"] + i * len(name):parts[b"OIDL"] + (i + 1) * len(name)]) for i in range(count)]
    facts = parts[b"CDAT"] + listed.index(name) * (len(name) + 16)
    if tree is not None:
        held[facts:facts + len(name)] = bytes.fromhex(tree)
    if no_parent:
        held[facts + len(name):facts + len(name) + 4] = (0x70000000).to_bytes(4, "big")
    # git writes the file as one that is only read.
    summary.chmod(0o644)
    summary.write_bytes(held)
