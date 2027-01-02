#!/usr/bin/env python3
"""Stage public native source packages from the exact generated library trees."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import tempfile
import tomllib
import xml.etree.ElementTree as ET

ORG = "system-design-foundry"
TARGETS = ("rust", "csharp", "go", "typescript")
PACKAGES = ("provenance_runtime", "provenance", "core_diag")
SOURCE_FILES = {
    "rust": ("src/lib.rs",),
    "csharp": ("Library.cs",),
    "go": ("library.go",),
    "typescript": ("index.ts", "tsconfig.json"),
}


def repo(package):
    return "core-diag" if package == "core_diag" else "provenance"


def names(package, producer):
    label = package.replace("_", "-")
    suffix = "-song" if producer == "song" else ""
    nuget = {
        "provenance_runtime": "Sdf.Provenance.Runtime",
        "provenance": "Sdf.Provenance",
        "core_diag": "Sdf.CoreDiag",
    }[package]
    if producer == "song":
        nuget += ".Song"
    return {
        "rust": f"sdf-{label}{suffix}",
        "csharp": nuget,
        "go": f"github.com/{ORG}/{repo(package)}/dist/go/{folder(package, producer)}",
        "typescript": f"@sdf/{label}{suffix}",
    }


def folder(package, producer):
    return producer + ("-runtime" if package == "provenance_runtime" else "")


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def dependencies(package):
    return PACKAGES[:PACKAGES.index(package)]


def stage_rust(source, destination, package, producer, version):
    original = tomllib.loads((source / "Cargo.toml").read_text())
    required = dependencies(package)
    if producer == "song":
        aliases = {"provenance_runtime": "chirp_retained_bytes", "provenance": "provenance"}
        declared = set(re.findall(
            r"(?m)^extern crate (?:r#)?(\w+);", (source / "src/lib.rs").read_text()
        ))
        expected = {aliases[dep] for dep in required}
    else:
        aliases = dict.fromkeys(required)
        declared = set(original.get("dependencies", {}))
        expected = set(required)
    if declared != expected:
        raise ValueError(f"{source}: unexpected Rust dependencies")
    manifest = original["package"]
    label = names(package, producer)["rust"]
    lines = [
        "[package]",
        f'name = "{label}"',
        f'version = "{version}"',
        f'edition = "{manifest["edition"]}"',
        'license = "Apache-2.0"',
        f'description = "{label} native library"',
        f'repository = "https://github.com/{ORG}/{repo(package)}"',
        "",
        "[lib]",
        f'name = "{manifest["name"]}"',
        "",
        "[dependencies]",
    ]
    for dependency in required:
        alias = aliases[dependency] or dependency
        published = names(dependency, producer)["rust"]
        lines.append(f'{alias} = {{ package = "{published}", version = "={version}" }}')
    (destination / "Cargo.toml").write_text("\n".join(lines) + "\n")


def stage_csharp(source, destination, package, producer, version):
    path = source / f"{package}.csproj"
    project = ET.parse(path)
    references = list(project.findall("./ItemGroup/ProjectReference"))
    if {Path(ref.attrib["Include"]).stem for ref in references} != set(dependencies(package)):
        raise ValueError(f"{source}: unexpected .NET project references")
    label = names(package, producer)["csharp"]
    for ref in references:
        dependency = Path(ref.attrib["Include"]).stem
        ref.tag = "PackageReference"
        ref.attrib.update(Include=names(dependency, producer)["csharp"], Version=f"[{version}]")
    properties = project.find("PropertyGroup")
    for field, value in {
        "PackageId": label,
        "AssemblyName": label,
        "Version": version,
        "Description": f"{label} native library",
        "PackageLicenseExpression": "Apache-2.0",
        "RepositoryUrl": f"https://github.com/{ORG}/{repo(package)}",
    }.items():
        element = properties.find(field)
        if element is None:
            element = ET.SubElement(properties, field)
        element.text = value
    ET.SubElement(properties, "PackageReadmeFile").text = "README.md"
    ET.SubElement(ET.SubElement(project.getroot(), "ItemGroup"), "None",
                           Include="README.md", Pack="true", PackagePath="/")
    ET.indent(project)
    project.write(destination / f"{package}.csproj", encoding="utf-8")


def rewrite_imports(destination, pattern, replacements):
    for path in destination.glob(pattern):
        source = path.read_text(encoding="utf-8")
        for dependency, name in replacements.items():
            # Chirp emits Go imports (including parenthesized imports) and
            # TypeScript import/export declarations using double quotes.
            if pattern == "*.go":
                source = re.sub(
                    r"(?ms)^import[ \t]*\(.*?^\)",
                    lambda match: match[0].replace(f'"{dependency}"', f'"{name}"'),
                    source,
                )
            source = re.sub(
                rf'(?m)^((?:import|export)\b[^\n]*?)"{re.escape(dependency)}"',
                lambda match: f'{match[1]}"{name}"',
                source,
            )
        path.write_text(source, encoding="utf-8")


def stage_go(source, destination, package, producer, version):
    original = (source / "go.mod").read_text()
    declared = set(re.findall(r"(?m)^require\s+(\S+)\s+", original))
    if declared != set(dependencies(package)):
        raise ValueError(f"{source}: unexpected Go dependencies")
    language = re.search(r"(?m)^go\s+(\S+)", original)[1]
    label = names(package, producer)["go"]
    imports = {dep: names(dep, producer)["go"] for dep in dependencies(package)}
    lines = [f"module {label}", "", f"go {language}"]
    lines.extend(f"require {path} v{version}" for path in imports.values())
    (destination / "go.mod").write_text("\n".join(lines) + "\n")
    rewrite_imports(destination, "*.go", imports)


def stage_typescript(source, destination, package, producer, version):
    manifest = json.loads((source / "package.json").read_text())
    if set(manifest.get("dependencies", {})) != set(dependencies(package)):
        raise ValueError(f"{source}: unexpected npm dependencies")
    imports = {dep: names(dep, producer)["typescript"] for dep in dependencies(package)}
    manifest.pop("private", None)
    manifest.update(
        name=names(package, producer)["typescript"],
        version=version,
        license="Apache-2.0",
        files=["dist"],
        repository={"type": "git", "url": f"git+https://github.com/{ORG}/{repo(package)}.git",
                    "directory": f"dist/typescript/{folder(package, producer)}"},
        publishConfig={"access": "public"},
    )
    if imports:
        manifest["dependencies"] = dict.fromkeys(imports.values(), version)
    write_json(destination / "package.json", manifest)
    rewrite_imports(destination, "*.ts", imports)


STAGE = {
    "rust": stage_rust,
    "csharp": stage_csharp,
    "go": stage_go,
    "typescript": stage_typescript,
}


def stage(args, output):
    if args.producer == "builder":
        seed = json.loads((args.provenance / "manifest.json").read_text())
        for file, digest in seed["outputs"].items():
            if hashlib.sha256((args.provenance / file).read_bytes()).hexdigest() != digest:
                raise ValueError(f"Provenance generated source differs from its receipt: {file}")
    for package in PACKAGES:
        root = args.core_diag if package == "core_diag" else args.provenance
        for target in args.target:
            source = root / target / package
            destination = output / repo(package) / "dist" / target / folder(package, args.producer)
            destination.mkdir(parents=True)
            files = SOURCE_FILES[target]
            if target == "rust" and args.producer == "song":
                files += tuple(
                    path.relative_to(source)
                    for path in sorted((source / "src").rglob("*.rs"))
                    if path.is_file() and path != source / "src/lib.rs"
                )
            if target == "go":
                if args.producer == "song" and package != "provenance_runtime":
                    files = ("implementation.go", "public.go")
                elif package == "core_diag":
                    files += ("sdf_byte_text.go",)
            for file in files:
                path = destination / file
                path.parent.mkdir(exist_ok=True, parents=True)
                shutil.copyfile(source / file, path)
            shutil.copyfile(args.license, destination / "LICENSE")
            label = names(package, args.producer)[target]
            (destination / "README.md").write_text(
                f"# {label}\n\n"
                f"Native {target} package generated by {args.producer.upper()} for System Design Forge.\n\n"
                f"See the [project documentation](https://github.com/{ORG}/{repo(package)}) "
                "for the API and examples.\n",
                encoding="utf-8",
            )
            STAGE[target](source, destination, package, args.producer, args.version)
    write_json(output / "release.json", {
        "producer": args.producer,
        "version": args.version,
        "targets": args.target,
        "sources": {
            str(path.relative_to(output)): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in sorted(output.rglob("*")) if path.is_file()
        },
    })


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--provenance", type=Path, required=True, help="generated Provenance root")
    parser.add_argument("--core-diag", type=Path, required=True, help="generated Core Diag root")
    parser.add_argument("--producer", required=True, choices=["builder", "song"])
    parser.add_argument("--version", required=True)
    parser.add_argument("--target", action="append", choices=TARGETS)
    parser.add_argument("--license", type=Path, default=Path(__file__).resolve().parents[2] / "LICENSE")
    parser.add_argument("--output", type=Path, required=True, help="new staging directory")
    args = parser.parse_args()
    if not re.fullmatch(r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)", args.version):
        parser.error("--version must be MAJOR.MINOR.PATCH")
    args.target = list(dict.fromkeys(args.target or TARGETS))
    if args.output.exists():
        parser.error("--output already exists")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.output.parent) as temp:
        candidate = Path(temp) / "candidate"
        stage(args, candidate)
        os.rename(candidate, args.output)


if __name__ == "__main__":
    main()
