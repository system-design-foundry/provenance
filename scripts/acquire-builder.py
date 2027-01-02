#!/usr/bin/env python3
"""Acquire canonical Builder 0.1.0 and its retained native bootstrap dependency."""
import argparse
from pathlib import Path
import subprocess
import sys

from builder_dependency import git, load_lock, verify


def acquire(source, provenance_assets=None):
    root = Path(__file__).resolve().parents[1]
    lock = load_lock(root)
    revision = lock["revision"]
    destination = root / lock["directory"]
    if any(p.is_symlink() for p in [destination, destination.parent]):
        raise ValueError("baseline destination must not use symlinks")
    if not destination.exists():
        if source is not None:
            source = source.resolve()
            if Path(git(source, "rev-parse", "--show-toplevel")).resolve() != source:
                raise ValueError("source must be a repository root")
            if git(source, "remote", "get-url", "origin") != lock["repository"]:
                raise ValueError("source repository identity differs from the lock")
            git(source, "cat-file", "-e", revision + "^{commit}")
        destination.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            ["git", "clone", "--no-hardlinks", "--no-checkout", "-c",
             "core.autocrlf=false", str(source or lock["repository"]), str(destination)], check=True
        )
        git(destination, "remote", "set-url", "origin", lock["repository"])
        git(destination, "checkout", "--detach", revision)
    verify(root)
    command = [sys.executable, str(destination / "tools/acquire-provenance.py")]
    if provenance_assets is not None:
        command += ["--assets", str(provenance_assets.resolve())]
    subprocess.run(command, cwd=destination, check=True)
    print("Canonical Builder and its retained native bootstrap dependency are ready")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--source", type=Path,
        help="optional local Builder Git object source; otherwise clone the canonical remote"
    )
    parser.add_argument(
        "--provenance-assets", type=Path,
        help="offline folder containing the exact retained Provenance release ZIP"
    )
    parser.add_argument(
        "--print-revision", action="store_true",
        help="print the validated Git pin for CI checkout without acquiring files"
    )
    args = parser.parse_args()
    if args.print_revision:
        print(load_lock(Path(__file__).resolve().parents[1])["revision"])
    else:
        acquire(args.source, args.provenance_assets)
