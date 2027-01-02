#!/usr/bin/env python3
"""Pack a native release candidate and install its packages in fresh consumers."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib
import zipfile

from stage_native_libraries import PACKAGES, TARGETS, folder, names, repo

PROBES = Path(__file__).resolve().with_name("native-probes")


def run(*command, cwd, env=None):
    subprocess.run(command, check=True, cwd=cwd, env=env)


def package_dirs(candidate, target, producer):
    return {
        package: candidate / repo(package) / "dist" / target / folder(package, producer)
        for package in PACKAGES
    }


def write_probe(destination, filename, replacements=None):
    source = (PROBES / filename).read_text(encoding="utf-8")
    for name, text in (replacements or {}).items():
        source = source.replace("{{" + name + "}}", text)
    (destination / filename).write_text(source, encoding="utf-8")


def rust_verify(work, packages, labels, version, *, producer):
    registry = work / "registry"
    index = registry / "index"
    index.mkdir(parents=True)
    config = work / "cargo-local.toml"
    config.write_text(
        '[source.crates-io]\nreplace-with = "native-release"\n'
        '[source.native-release]\n'
        f"local-registry = {json.dumps(str(registry))}\n"
    )
    env = dict(os.environ, CARGO_TARGET_DIR=str(work / "target"), CARGO_HOME=str(work / "cargo"))
    for package, directory in packages.items():
        label = labels[package]
        run("cargo", "--config", config, "package", "--offline", "--allow-dirty",
            "--no-verify", cwd=directory, env=env)
        archive = registry / f"{label}-{version}.crate"
        shutil.copyfile(work / "target/package" / archive.name, archive)
        manifest = tomllib.loads((directory / "Cargo.toml").read_text())
        deps = [
            {"name": alias, "req": dep["version"], "features": [], "optional": False,
             "default_features": True, "target": None, "kind": "normal", "registry": None,
             "package": dep["package"]}
            for alias, dep in manifest["dependencies"].items()
        ]
        entry = index / label[:2] / label[2:4] / label
        entry.parent.mkdir(parents=True, exist_ok=True)
        entry.write_text(json.dumps({
            "name": label, "vers": version, "deps": deps, "features": {}, "yanked": False,
            "cksum": hashlib.sha256(archive.read_bytes()).hexdigest(),
        }) + "\n")
    consumer = work / "consumer"
    source = consumer / "src"
    source.mkdir(parents=True)
    constructors = "make_diagnostic, make_diagnostic_set, make_message, make_source_snapshot"
    bytes_from_vec = "std::convert::identity"
    if producer == "song":
        constructors = (
            "make_Diagnostic as make_diagnostic, make_DiagnosticSet as make_diagnostic_set, "
            "make_Message as make_message, make_SourceSnapshot as make_source_snapshot"
        )
        bytes_from_vec = "provenance::RetainedBytes::from_vec"
    write_probe(source, "main.rs", {"constructors": constructors, "bytes_from_vec": bytes_from_vec})
    (consumer / "Cargo.toml").write_text(
        '[package]\nname = "native-probe"\nversion = "0.0.0"\nedition = "2021"\n'
        '[dependencies]\n' + "".join(
            f'{alias} = {{ package = "{labels[alias]}", version = "={version}" }}\n'
            for alias in ("provenance", "core_diag")
        )
    )
    run("cargo", "--config", config, "run", "--offline", cwd=consumer, env=env)


def dotnet_verify(work, packages, labels, version):
    feed = work / "feed"
    feed.mkdir()
    env = dict(os.environ, DOTNET_CLI_HOME=str(work / "dotnet"),
               NUGET_PACKAGES=str(work / "nuget-cache"), DOTNET_NOLOGO="1",
               DOTNET_CLI_TELEMETRY_OPTOUT="1")
    for directory in packages.values():
        run("dotnet", "pack", "--output", feed, f"-p:RestoreSources={feed}", cwd=directory, env=env)
    consumer = work / "consumer"
    consumer.mkdir()
    write_probe(consumer, "Program.cs")
    references = "".join(
        f'<PackageReference Include="{labels[alias]}" Version="[{version}]" />'
        for alias in ("provenance", "core_diag")
    )
    (consumer / "probe.csproj").write_text(
        '<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net10.0</TargetFramework>'
        '<OutputType>Exe</OutputType></PropertyGroup><ItemGroup>'
        + references + '</ItemGroup></Project>'
    )
    run("dotnet", "restore", "--source", feed, cwd=consumer, env=env)
    run("dotnet", "run", "--no-restore", cwd=consumer, env=env)


def go_verify(work, packages, labels, version):
    proxy = work / "proxy"
    version = "v" + version
    for package, directory in packages.items():
        label = labels[package]
        endpoint = proxy / label / "@v"
        endpoint.mkdir(parents=True)
        (endpoint / "list").write_text(version + "\n")
        (endpoint / f"{version}.info").write_text(json.dumps({
            "Version": version, "Time": "2026-01-01T00:00:00Z",
        }))
        shutil.copyfile(directory / "go.mod", endpoint / f"{version}.mod")
        with zipfile.ZipFile(endpoint / f"{version}.zip", "w") as archive:
            for file in sorted(directory.iterdir()):
                archive.write(file, f"{label}@{version}/{file.name}")
    consumer = work / "consumer"
    consumer.mkdir()
    write_probe(consumer, "main.go", labels)
    (consumer / "go.mod").write_text(
        "module example.com/native-probe\n\ngo 1.23\n"
        + "".join(f"require {label} {version}\n" for label in labels.values())
    )
    env = dict(os.environ, GOPROXY=proxy.as_uri(), GOSUMDB="off", GOWORK="off",
               GOMODCACHE=str(work / "module-cache"), GOCACHE=str(work / "go-cache"))
    run("go", "run", "-mod=mod", ".", cwd=consumer, env=env)


def npm_verify(work, packages, labels, version, tsc):
    archives = work / "archives"
    archives.mkdir()
    for package, directory in packages.items():
        dependencies = json.loads((directory / "package.json").read_text()).get("dependencies", {})
        for dep, label in labels.items():
            if label in dependencies:
                link = directory / "node_modules" / label
                link.parent.mkdir(parents=True, exist_ok=True)
                link.symlink_to(packages[dep], target_is_directory=True)
        run("node", tsc, "-p", directory, cwd=directory)
        run("npm", "pack", "--offline", "--ignore-scripts", "--cache", work / "npm-cache",
            "--pack-destination", archives, cwd=directory)
    consumer = work / "consumer"
    consumer.mkdir()
    write_probe(consumer, "main.ts", labels)
    (consumer / "package.json").write_text('{"name":"native-probe","private":true}\n')
    run("npm", "install", "--offline", "--ignore-scripts", "--no-audit", "--no-fund",
        "--cache", work / "npm-cache", *sorted(archives.glob("*.tgz")), cwd=consumer)
    run("node", tsc, "--strict", "--target", "es2022", "--module", "commonjs", "main.ts", cwd=consumer)
    run("node", "main.js", cwd=consumer)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--target", action="append", choices=TARGETS)
    parser.add_argument("--artifacts", type=Path, help="new directory for verified archives")
    parser.add_argument("--tsc", type=Path, help="TypeScript compiler JavaScript entry point")
    args = parser.parse_args()
    receipt = json.loads((args.candidate / "release.json").read_text())
    targets = list(dict.fromkeys(args.target or receipt["targets"]))
    if not set(targets) <= set(receipt["targets"]):
        parser.error("requested target is not present in this candidate")
    if args.artifacts and args.artifacts.exists():
        parser.error("--artifacts already exists")
    if "typescript" in targets and not args.tsc:
        parser.error("--tsc is required for TypeScript verification")
    producer, version = receipt["producer"], receipt["version"]
    actual = {
        file.relative_to(args.candidate).as_posix(): hashlib.sha256(file.read_bytes()).hexdigest()
        for repository in ("core-diag", "provenance")
        for file in (args.candidate / repository).rglob("*") if file.is_file()
    }
    if actual != receipt["sources"]:
        raise ValueError("candidate source files differ from the staging receipt")
    with tempfile.TemporaryDirectory(prefix="sdf-native-test-") as scratch:
        work = Path(scratch)
        for target in targets:
            print(f"Verifying {producer} {target} {version}", flush=True)
            target_work = work / target
            target_work.mkdir()
            packages = package_dirs(args.candidate, target, producer)
            for package, directory in packages.items():
                copy = target_work / package
                shutil.copytree(directory, copy)
                packages[package] = copy
            labels = {package: names(package, producer)[target] for package in packages}
            if target == "typescript":
                npm_verify(target_work, packages, labels, version, args.tsc.resolve())
            elif target == "rust":
                rust_verify(target_work, packages, labels, version, producer=producer)
            else:
                implementations = {"csharp": dotnet_verify, "go": go_verify}
                implementations[target](target_work, packages, labels, version)
        if args.artifacts:
            args.artifacts.mkdir(parents=True)
            paths = {"rust": ("registry", "*.crate"), "csharp": ("feed", "*.nupkg"),
                     "typescript": ("archives", "*.tgz")}
            for target in paths.keys() & set(targets):
                directory, pattern = paths[target]
                for archive in (work / target / directory).glob(pattern):
                    shutil.copyfile(archive, args.artifacts / archive.name)
            with (args.artifacts / "SHA256SUMS").open("w") as checksums:
                for archive in sorted(args.artifacts.iterdir()):
                    if archive.name != "SHA256SUMS":
                        checksums.write(f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n")


if __name__ == "__main__":
    main()
