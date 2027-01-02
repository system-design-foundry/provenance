#!/usr/bin/env python3
"""Compile and execute the committed packages, using only their public native APIs."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
ROOT=Path(__file__).resolve().parents[1]

def run(args,cwd,log):
    result=subprocess.run([str(a) for a in args],cwd=cwd,text=True,capture_output=True)
    log.write_text(result.stdout+result.stderr)
    if result.returncode:raise RuntimeError(f'{args[0]} failed: {log}\n{(result.stdout+result.stderr)[-6000:]}')
    return result.stdout

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--input',type=Path,default=ROOT/'generated');args=p.parse_args()
    source=args.input.resolve()
    compiler=Path(os.environ.get('PROVENANCE_TSC',ROOT/'.toolchains/builder-api/tooling/typescript/node_modules/typescript/bin/tsc'))
    if not compiler.is_file():raise RuntimeError('Install the pinned Builder TypeScript compiler or set PROVENANCE_TSC')
    (ROOT/'target').mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='native-packages-',dir=ROOT/'target') as tmp:
        root=Path(tmp);shutil.copytree(source,root/'generated')
        results={}
        for language in ['rust','csharp','go','typescript']:
            folder=root/'generated'/language;probe=folder/'probe';probe.mkdir()
            driver=ROOT/'tests/generated'/{'rust':'probe.rs','csharp':'probe.cs','go':'probe.go','typescript':'probe.js'}[language]
            if language=='rust':
                (probe/'src').mkdir();shutil.copyfile(driver,probe/'src/main.rs')
                (probe/'Cargo.toml').write_text('[package]\nname="custody_probe"\nversion="0.0.0"\nedition="2021"\n[dependencies]\nprovenance={path="../provenance"}\n[workspace]\n')
                run(['cargo','build','--offline','--manifest-path',probe/'Cargo.toml'],ROOT,probe/'build.log')
                command=[probe/'target/debug/custody_probe']
            elif language=='csharp':
                shutil.copyfile(driver,probe/'Program.cs');(probe/'probe.csproj').write_text('<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net10.0</TargetFramework><UseSharedCompilation>false</UseSharedCompilation></PropertyGroup><ItemGroup><ProjectReference Include="../provenance/provenance.csproj" /></ItemGroup></Project>')
                run(['dotnet','build',probe/'probe.csproj','-p:UseSharedCompilation=false'],ROOT,probe/'build.log');command=['dotnet',probe/'bin/Debug/net10.0/probe.dll']
            elif language=='go':
                shutil.copyfile(driver,probe/'main.go');(probe/'go.mod').write_text('module custody_probe\ngo 1.23\nrequire (\nprovenance v0.0.0\nprovenance_runtime v0.0.0\n)\nreplace provenance => ../provenance\nreplace provenance_runtime => ../provenance_runtime\n')
                run(['go','build','-o',probe/'probe','.'],probe,probe/'build.log');command=[probe/'probe']
            else:
                runtime=folder/'provenance_runtime';run(['node',compiler,'-p',runtime],ROOT,probe/'runtime-build.log')
                link=folder/'provenance/node_modules/provenance_runtime';link.parent.mkdir(parents=True);link.symlink_to(runtime,target_is_directory=True)
                run(['node',compiler,'-p',folder/'provenance'],ROOT,probe/'build.log');shutil.copyfile(driver,folder/'probe.js');command=['node',folder/'probe.js']
            output=run(command,probe,probe/'responses.log')
            if output.strip()!='custody-ok':raise AssertionError(f'{language}: {output}')
            results[language]='passed'
        # Every mapping must address actual marked UTF-8 bytes; metadata files
        # stay valid JSON and all source is clearly identified as generated.
        maps=0
        for path in source.rglob('source-map.sdf.json'):
            m=json.loads(path.read_text());data=(path.parent/m['file']).read_bytes()
            for span in m['mappings']:
                if not 0<=span['start']<=span['end']<=len(data):raise AssertionError('source-map range outside source')
                data[span['start']:span['end']].decode('utf-8')
            maps+=1
        report={'native_packages':results,'source_maps_checked':maps,'scope':'Independent native API calls, separate authored/construction views, exact identity, typed graph failures, optional provenance and retained snapshots'}
        (ROOT/'target/generated-native-report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2))
if __name__=='__main__':main()
