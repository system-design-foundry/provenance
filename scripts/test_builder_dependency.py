"""Exercise the exact-commit acquisition boundary without network access."""
import contextlib
import copy
import io
import json
from pathlib import Path
import subprocess
import tempfile
import tomllib
import unittest

from builder_dependency import git, load_lock, verify

ROOT = Path(__file__).resolve().parents[1]


class BuilderDependencyTests(unittest.TestCase):
    def test_manifest_and_lock_select_the_same_canonical_package(self):
        lock = load_lock(ROOT)
        dependency = tomllib.loads((ROOT / "Cargo.toml").read_text())["dependencies"]
        self.assertEqual(list(dependency), ["chirp"])
        self.assertEqual(dependency["chirp"], {
            "features": ["linking"],
            "version": "=" + lock["version"],
            "path": (Path(lock["directory"]) / Path(lock["manifest"]).parent).as_posix(),
        })

    def test_mutable_or_foreign_lock_inputs_are_rejected(self):
        original = load_lock(ROOT)
        for field, value in [
            ("revision", "main"),
            ("revision", "f" * 40 + "\n"),
            ("repository", "https://github.com/other/builder-api.git"),
            ("directory", "../builder-api"),
            ("manifest", "../Cargo.toml"),
            ("manifest", "v2/Cargo.toml"),
            ("package", "sdf-builder-v2"),
            ("version", "0.0.0"),
        ]:
            with self.subTest(field=field), tempfile.TemporaryDirectory() as folder:
                root = Path(folder)
                (root / "dependencies").mkdir()
                lock = copy.deepcopy(original)
                lock[field] = value
                (root / "dependencies/builder.json").write_text(json.dumps(lock))
                with self.assertRaises(ValueError):
                    load_lock(root)

    def test_existing_checkout_drift_is_rejected_without_resetting_it(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            lock = load_lock(ROOT)
            cache = root / lock["directory"]
            cache.mkdir(parents=True)
            manifest = cache / lock["manifest"]
            manifest.write_text('[package]\nname="chirp"\nversion="0.1.0"\n')
            git(cache, "init", "--quiet")
            git(cache, "add", ".")
            git(cache, "-c", "user.name=Dependency Test", "-c", "user.email=test@example.invalid",
                "commit", "--quiet", "-m", "fixture")
            git(cache, "remote", "add", "origin", lock["repository"])
            lock["revision"] = git(cache, "rev-parse", "HEAD")
            (root / "dependencies").mkdir()
            pin = root / "dependencies/builder.json"
            pin.write_text(json.dumps(lock))
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(verify(root), lock)

            original = manifest.read_bytes()
            manifest.write_bytes(original + b"# user edit\n")
            with self.assertRaisesRegex(ValueError, "source changes"):
                verify(root)
            self.assertEqual(manifest.read_bytes(), original + b"# user edit\n")
            manifest.write_bytes(original)

            git(cache, "remote", "set-url", "origin", "https://example.invalid/other.git")
            with self.assertRaisesRegex(ValueError, "identity differs"):
                verify(root)
            self.assertEqual(git(cache, "remote", "get-url", "origin"), "https://example.invalid/other.git")
            git(cache, "remote", "set-url", "origin", lock["repository"])

            lock["revision"] = "f" * 40
            pin.write_text(json.dumps(lock))
            with self.assertRaisesRegex(ValueError, "revision differs"):
                verify(root)
            self.assertNotEqual(git(cache, "rev-parse", "HEAD"), lock["revision"])

    def test_revision_is_available_without_acquiring_a_checkout(self):
        output = subprocess.check_output([
            "python3", str(ROOT / "scripts/acquire-builder.py"), "--print-revision",
        ], text=True)
        self.assertEqual(output.strip(), load_lock(ROOT)["revision"])


if __name__ == "__main__":
    unittest.main()
