#!/usr/bin/env python3
"""Reproduce committed packages from exact Git inputs; reject source/output drift."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from builder_dependency import verify

ROOT=Path(__file__).resolve().parents[1]
OUTPUT=ROOT/'generated'
def git(*args):return subprocess.check_output(['git','-C',str(ROOT),*args]).decode().strip()
def sha(data):return hashlib.sha256(data).hexdigest()
def inputs():
    paths=[ROOT/'Cargo.toml',ROOT/'Cargo.lock',ROOT/'dependencies/builder.json',ROOT/'examples/generate.rs']
    paths += [ROOT/'scripts'/name for name in ['generate.py','check-builder.py','builder_dependency.py','acquire-builder.py']]
    paths+=sorted((ROOT/'src').rglob('*.rs'))
    return {str(p.relative_to(ROOT)):sha(p.read_bytes()) for p in paths}
def check_retained():
    receipt = OUTPUT / "manifest.json"
    manifest = json.loads(receipt.read_text())
    if manifest.get("format") != "sdf.provenance.generated@1" or manifest.get("generated") is not True:
        raise SystemExit("Expected a retained Provenance output manifest.")
    actual = {
        path.relative_to(OUTPUT).as_posix(): sha(path.read_bytes())
        for path in OUTPUT.rglob("*")
        if path.is_file() and path != receipt
    }
    if actual != manifest["outputs"]:
        raise SystemExit("Retained generated package files differ from the manifest.")
    print(f"Verified {len(actual)} retained native files against their manifest.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="Reproduce output from committed producer inputs")
    mode.add_argument("--check-retained", action="store_true", help="Verify the checked-in output files against their manifest")
    args = parser.parse_args()
    if args.check_retained:
        check_retained()
        return
    pin=verify(ROOT)
    current=inputs();receipt=OUTPUT/'manifest.json'
    recorded=json.loads(receipt.read_text()) if receipt.exists() else None
    producer=recorded['producer_revision'] if recorded and recorded['inputs']==current else git('rev-parse','HEAD')
    if recorded:
        existing={str(p.relative_to(OUTPUT)):sha(p.read_bytes()) for p in OUTPUT.rglob('*') if p.is_file() and p!=receipt}
        if not args.check and existing!=recorded['outputs']:raise SystemExit('Refusing to overwrite edited generated files; use --check to identify drift and restore the recorded artifacts first.')
    elif OUTPUT.exists():raise SystemExit('Refusing to replace an existing generated tree without its ownership manifest.')
    if args.check and (not recorded or recorded['inputs']!=current):raise SystemExit('Generated inputs changed; commit recipe changes, then regenerate.')
    for path,digest in current.items():
        data=subprocess.check_output(['git','-C',str(ROOT),'show',f'{producer}:{path}'])
        if sha(data)!=digest:raise SystemExit(f'{path} differs from committed producer {producer}; commit source before generation.')
    builder=pin['revision']
    bootstrap=json.loads((ROOT/pin['directory']/'dependencies/provenance.lock.json').read_text())
    (ROOT/'target').mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='regenerate-',dir=ROOT/'target') as temporary:
        stage=Path(temporary)
        subprocess.run(['cargo','run','--offline','--locked','--example','generate','--',stage,producer,builder],check=True,cwd=ROOT)
        outputs={str(p.relative_to(stage)):sha(p.read_bytes()) for p in sorted(stage.rglob('*')) if p.is_file()}
        manifest={'format':'sdf.provenance.generated@1','generated':True,'producer_revision':producer,'builder_revision':builder,'inputs':current,'outputs':outputs,'libraries':['sdf.provenance@0.2.0',f'sdf.provenance.custody@{producer}'],'source_maps':True,'backend_options':{},'regenerate':'python3 scripts/generate.py','bootstrap_dependency':bootstrap,'bootstrap':'Builder consumes the previously published native Provenance seed; this recipe is not a build dependency of its own Builder.'}
        data=json.dumps(manifest,indent=2)+'\n'
        if args.check:
            actual={str(p.relative_to(OUTPUT)):sha(p.read_bytes()) for p in sorted(OUTPUT.rglob('*')) if p.is_file() and p!=receipt}
            if actual!=outputs or receipt.read_text()!=data:raise SystemExit('Generated outputs differ: edit source recipes and regenerate; do not edit generated files.')
            print(f'All {len(outputs)} generated files reproduce exactly from {producer} using Builder {builder}')
        else:
            # Own only the generated tree; build/verification outputs stay under target.
            if OUTPUT.exists():shutil.rmtree(OUTPUT)
            shutil.copytree(stage,OUTPUT);receipt.write_text(data)
            print(f'Wrote {len(outputs)} generated files, with exact source and Builder Git inputs.')
if __name__=='__main__':main()
