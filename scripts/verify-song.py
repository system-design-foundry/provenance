#!/usr/bin/env python3
"""Build the SONG provenance source and run its native Rust conformance tests."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("song", type=Path, help="path to a built SONG compiler")
    args = parser.parse_args()
    compiler = args.song.resolve()
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="song-provenance-", dir=target) as directory:
        output = Path(directory) / "build"
        subprocess.run(
            [
                compiler,
                "build",
                "song/core.song",
                "song/custody.song",
                "song/token.song",
                "tests/song/token.song",
                "--target",
                "rust",
                "--output",
                output,
            ],
            cwd=ROOT,
            check=True,
        )
        product = output / "song_output"
        tests = product / "tests"
        tests.mkdir()
        shutil.copyfile(ROOT / "tests/song/conformance.rs", tests / "conformance.rs")
        subprocess.run(
            ["cargo", "test", "--offline", "--test", "conformance"],
            cwd=product,
            check=True,
        )


if __name__ == "__main__":
    main()
