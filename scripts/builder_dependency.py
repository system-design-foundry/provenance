"""The canonical Builder identity and checkout validation shared by acquisition and generation."""
import json
from pathlib import Path
import subprocess
import tomllib


def git(root, *args):
    return subprocess.check_output(
        ["git", "-C", str(root), *args], text=True
    ).strip()


def load_lock(root):
    lock = json.loads((root / "dependencies/builder.json").read_text())
    if lock["schema_version"] != 1 or lock["directory"] != ".toolchains/builder-api":
        raise ValueError("unsupported baseline lock")
    if (lock.get("package"), lock.get("version"), lock.get("manifest")) != (
        "chirp", "0.1.0", "Cargo.toml"
    ):
        raise ValueError("unsupported canonical Builder package")
    revision = lock["revision"]
    if len(revision) != 40 or any(c not in "0123456789abcdef" for c in revision):
        raise ValueError("baseline revision must be a full commit ID")
    if lock["repository"] != "https://github.com/system-design-foundry/chirp.git":
        raise ValueError("unsupported Builder repository")
    return lock


def verify(root):
    lock = load_lock(root)
    revision = lock["revision"]
    destination = root / lock["directory"]
    if any(p.is_symlink() for p in [destination, destination.parent]):
        raise ValueError("Builder destination must not use symlinks")
    if Path(git(destination, "rev-parse", "--show-toplevel")).resolve() != destination:
        raise ValueError("baseline is not an independent repository")
    if git(destination, "rev-parse", "HEAD") != revision:
        raise ValueError("existing baseline revision differs; left unchanged")
    if git(destination, "remote", "get-url", "origin") != lock["repository"]:
        raise ValueError("existing baseline repository identity differs")
    status = git(destination, "status", "--porcelain=v1", "--untracked-files=all")
    if status:
        raise ValueError("existing baseline has source changes; left unchanged")
    manifest = tomllib.loads((destination / lock["manifest"]).read_text())
    if (manifest["package"]["name"], manifest["package"]["version"]) != (
        lock["package"], lock["version"]
    ):
        raise ValueError("acquired source does not contain the pinned canonical package")
    print(f"Verified canonical Builder {lock['version']} {revision} at {destination}")
    return lock
