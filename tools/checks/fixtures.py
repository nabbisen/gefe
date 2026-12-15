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
                           *arguments], capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        raise AssertionError("git %s failed in a fixture: %s" % (" ".join(arguments), done.stderr))
    return done.stdout


def repository(root):
    pathlib.Path(root).mkdir(parents=True, exist_ok=True)
    git(root, "init", "--quiet")
    return root


def commit(root, message):
    git(root, "add", "--all")
    git(root, "commit", "--quiet", "--allow-empty", "-m", message)
    return git(root, "rev-parse", "HEAD").strip()


def lock(root):
    """Write the lock file of a fixture, without a network."""
    done = subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=str(root), capture_output=True, text=True)
    if done.returncode != 0:
        raise AssertionError("the lock file of a fixture could not be written: %s" % done.stderr)
