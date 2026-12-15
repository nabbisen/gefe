"""Read the packages of a workspace, as Cargo sees them.

The checks of this folder ask Cargo and do not parse a manifest themselves, but
for the one thing that Cargo does not report: whether a package inherits the
lints of the workspace.

Standard library only.
"""
import json
import pathlib
import subprocess
import tomllib


class CheckError(Exception):
    """A check could not be made. This is a failure, never a pass."""


class Dependency:
    def __init__(self, raw):
        self.name = raw["name"]
        self.kind = raw["kind"] or "normal"          # normal, dev or build
        self.requirement = raw["req"]
        self.path = raw.get("path")
        self.default_features = raw["uses_default_features"]
        self.features = raw["features"]
        self.registry = raw.get("registry")
        self.source = raw.get("source")


class Package:
    def __init__(self, raw):
        self.name = raw["name"]
        self.version = raw["version"]
        self.manifest = pathlib.Path(raw["manifest_path"])
        self.directory = self.manifest.parent
        self.dependencies = [Dependency(d) for d in raw["dependencies"]]
        self.target_kinds = sorted({k for t in raw["targets"] for k in t["kind"]})
        self.features = raw["features"]
        # None: may be published anywhere. []: `publish = false`.
        self.publish = raw["publish"]
        self.license = raw["license"]
        self.rust_version = raw["rust_version"]
        self.edition = raw["edition"]
        self.table = tomllib.loads(self.manifest.read_text(encoding="utf-8"))


def cargo(root, *args):
    """Run cargo in `root`, and return what it wrote. Raises CheckError when it fails."""
    done = subprocess.run(["cargo", *args], cwd=root, capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        raise CheckError("cargo %s failed:\n%s" % (" ".join(args), done.stderr.strip()))
    return done.stdout


def load(root):
    """The packages of the workspace at `root`, by name, and the manifest of the workspace."""
    root = pathlib.Path(root)
    raw = json.loads(cargo(root, "metadata", "--format-version", "1", "--no-deps", "--locked", "--offline"))
    members = set(raw["workspace_members"])
    packages = {p["name"]: Package(p) for p in raw["packages"] if p["id"] in members}
    table = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    return packages, table
