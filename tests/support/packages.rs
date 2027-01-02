use sdf_provenance::builder::artifacts::*;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
fn good(o: Output, dir: &Path) -> Output {
    assert!(
        o.status.success(),
        "{}\n{}\n{}",
        dir.display(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    o
}
pub fn compile_and_run(
    kind: u8,
    root: &Path,
    manifest: &ArtifactManifest,
    diagnostics: &ArtifactManifest,
) -> String {
    let name = |p: &str| {
        &manifest
            .functions
            .iter()
            .find(|f| f.export.path == vec![p.to_owned()])
            .unwrap()
            .native_name
    };
    let lifetime = name("lifetime");
    let run = name("run");
    let returned = name("returned");
    let failure = name("failure");
    let trap = name("trap");
    let count = &diagnostics
        .functions
        .iter()
        .find(|f| f.export.path == vec!["count".to_owned()])
        .unwrap()
        .native_name;
    let trace = &diagnostics
        .functions
        .iter()
        .find(|f| f.export.path == vec!["trace".to_owned()])
        .unwrap()
        .native_name;
    match kind {
        0 => {
            good(
                Command::new("cargo")
                    .args(["build", "--offline", "--manifest-path"])
                    .arg(root.join("provider/Cargo.toml"))
                    .output()
                    .unwrap(),
                root,
            );
            good(
                Command::new("cargo")
                    .args(["build", "--offline", "--manifest-path"])
                    .arg(root.join("diagnostics/Cargo.toml"))
                    .output()
                    .unwrap(),
                root,
            );
            good(
                Command::new("cargo")
                    .args(["build", "--offline", "--manifest-path"])
                    .arg(root.join("reader/Cargo.toml"))
                    .output()
                    .unwrap(),
                root,
            );
            good(
                Command::new("cargo")
                    .args(["build", "--offline", "--manifest-path"])
                    .arg(root.join("consumer/Cargo.toml"))
                    .output()
                    .unwrap(),
                root,
            );
            let driver = root.join("driver");
            fs::create_dir_all(driver.join("src")).unwrap();
            fs::write(driver.join("Cargo.toml"),"[package]\nname=\"driver\"\nversion=\"0.0.0\"\nedition=\"2021\"\n[dependencies]\nconsumer={path=\"../consumer\"}\ndiagnostics={path=\"../diagnostics\"}\n").unwrap();
            fs::write(
                driver.join("src/main.rs"),
                format!("fn main(){{println!(\"{{}}\",consumer::{run}());println!(\"{{}}\",diagnostics::{count}());println!(\"{{}}\",diagnostics::{trace}());println!(\"{{}}\",consumer::{returned}());println!(\"{{}}\",diagnostics::{count}());println!(\"{{}}\",diagnostics::{trace}());println!(\"{{}}\",consumer::{failure}());println!(\"{{}}\",diagnostics::{count}());println!(\"{{}}\",diagnostics::{trace}());println!(\"{{}}\",consumer::{lifetime}());println!(\"{{}}\",diagnostics::{count}());println!(\"{{}}\",diagnostics::{trace}());assert!(std::panic::catch_unwind(consumer::{trap}).is_err());println!(\"trap\");println!(\"{{}}\",diagnostics::{count}());println!(\"{{}}\",diagnostics::{trace}());println!(\"{{}}\",consumer::{lifetime}());println!(\"{{}}\",diagnostics::{count}());println!(\"{{}}\",diagnostics::{trace}());}}"),
            )
            .unwrap();
            String::from_utf8(
                good(
                    Command::new("cargo")
                        .args(["run", "--quiet", "--offline", "--manifest-path"])
                        .arg(driver.join("Cargo.toml"))
                        .output()
                        .unwrap(),
                    root,
                )
                .stdout,
            )
            .unwrap()
        }
        1 => {
            fs::write(
                root.join("NuGet.Config"),
                "<configuration><packageSources><clear /></packageSources></configuration>",
            )
            .unwrap();
            let dotnet = |path: &Path| {
                let mut c = Command::new("dotnet");
                c.args([
                    "build",
                    "--disable-build-servers",
                    "-m:1",
                    "-p:UseSharedCompilation=false",
                    "-nodeReuse:false",
                    "--nologo",
                    "--verbosity",
                    "quiet",
                ])
                .arg(path)
                .env(
                    "DOTNET_CLI_HOME",
                    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/dotnet-home"),
                )
                .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1");
                c
            };
            good(
                dotnet(&root.join("provider/provider.csproj"))
                    .output()
                    .unwrap(),
                root,
            );
            good(
                dotnet(&root.join("diagnostics/diagnostics.csproj"))
                    .output()
                    .unwrap(),
                root,
            );
            good(
                dotnet(&root.join("reader/reader.csproj")).output().unwrap(),
                root,
            );
            good(
                dotnet(&root.join("consumer/consumer.csproj"))
                    .output()
                    .unwrap(),
                root,
            );
            let driver = root.join("driver");
            fs::create_dir_all(&driver).unwrap();
            fs::write(driver.join("driver.csproj"),"<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net10.0</TargetFramework></PropertyGroup><ItemGroup><ProjectReference Include=\"../consumer/consumer.csproj\"/><ProjectReference Include=\"../diagnostics/diagnostics.csproj\"/><ProjectReference Include=\"../shared_runtime/shared_runtime.csproj\"/></ItemGroup></Project>").unwrap();
            fs::write(driver.join("Program.cs"),format!("foreach(var f in new System.Func<Fixtures.shared_runtime.SdfValue>[]{{Fixtures.consumer.SdfProgram.{run},Fixtures.diagnostics.SdfProgram.{count},Fixtures.diagnostics.SdfProgram.{trace},Fixtures.consumer.SdfProgram.{returned},Fixtures.diagnostics.SdfProgram.{count},Fixtures.diagnostics.SdfProgram.{trace},Fixtures.consumer.SdfProgram.{failure},Fixtures.diagnostics.SdfProgram.{count},Fixtures.diagnostics.SdfProgram.{trace},Fixtures.consumer.SdfProgram.{lifetime},Fixtures.diagnostics.SdfProgram.{count},Fixtures.diagnostics.SdfProgram.{trace},Fixtures.consumer.SdfProgram.{trap},Fixtures.diagnostics.SdfProgram.{count},Fixtures.diagnostics.SdfProgram.{trace},Fixtures.consumer.SdfProgram.{lifetime},Fixtures.diagnostics.SdfProgram.{count},Fixtures.diagnostics.SdfProgram.{trace}}}) System.Console.WriteLine(Fixtures.shared_runtime.SdfProgram.SdfObserve(f));")).unwrap();
            good(
                dotnet(&driver.join("driver.csproj")).output().unwrap(),
                root,
            );
            String::from_utf8(
                good(
                    Command::new("dotnet")
                        .arg(driver.join("bin/Debug/net10.0/driver.dll"))
                        .output()
                        .unwrap(),
                    root,
                )
                .stdout,
            )
            .unwrap()
        }
        2 => {
            let compiler = std::env::var_os("PROVENANCE_TSC")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join(".toolchains/builder-api/tooling/typescript/node_modules/typescript/bin/tsc"));
            assert!(
                compiler.is_file(),
                "Install the pinned Builder TypeScript compiler or set PROVENANCE_TSC"
            );
            for unit in [
                "shared_runtime",
                "provider",
                "diagnostics",
                "reader",
                "consumer",
            ] {
                let modules = root.join(unit).join("node_modules");
                fs::create_dir_all(&modules).unwrap();
                let dependencies: &[&str] = match unit {
                    "shared_runtime" => &[],
                    "provider" => &["shared_runtime"],
                    "diagnostics" => &["shared_runtime", "provider"],
                    "reader" => &["shared_runtime", "provider", "diagnostics"],
                    _ => &["shared_runtime", "provider", "diagnostics", "reader"],
                };
                for dep in dependencies {
                    std::os::unix::fs::symlink(
                        root.join(dep),
                        modules.join(format!("fixture-{dep}")),
                    )
                    .unwrap();
                }
                good(
                    Command::new("node")
                        .arg(&compiler)
                        .arg("--project")
                        .arg(root.join(unit))
                        .output()
                        .unwrap(),
                    root,
                );
            }
            let driver = root.join("driver.js");
            fs::write(&driver,format!("const r=require('./shared_runtime');const c=require('./consumer');const d=require('./diagnostics');for(const f of [c.{run},d.{count},d.{trace},c.{returned},d.{count},d.{trace},c.{failure},d.{count},d.{trace},c.{lifetime},d.{count},d.{trace},c.{trap},d.{count},d.{trace},c.{lifetime},d.{count},d.{trace}]) console.log(r.SdfObserve(f));")).unwrap();
            String::from_utf8(good(Command::new("node").arg(driver).output().unwrap(), root).stdout)
                .unwrap()
        }
        _ => {
            for unit in [
                "shared_runtime",
                "provider",
                "diagnostics",
                "reader",
                "consumer",
            ] {
                good(
                    Command::new("go")
                        .args(["build", "."])
                        .env("GOWORK", "off")
                        .env("GOPROXY", "off")
                        .env(
                            "GOCACHE",
                            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/go-cache"),
                        )
                        .current_dir(root.join(unit))
                        .output()
                        .unwrap(),
                    root,
                );
            }
            let driver = root.join("driver");
            fs::create_dir_all(&driver).unwrap();
            fs::write(driver.join("go.mod"),"module example.test/driver\ngo 1.23\nrequire (\n example.test/reader v0.0.0\n example.test/consumer v0.0.0\n example.test/provider v0.0.0\n example.test/diagnostics v0.0.0\n example.test/shared_runtime v0.0.0\n)\nreplace example.test/reader => ../reader\nreplace example.test/consumer => ../consumer\nreplace example.test/provider => ../provider\nreplace example.test/diagnostics => ../diagnostics\nreplace example.test/shared_runtime => ../shared_runtime\n").unwrap();
            fs::write(driver.join("main.go"),format!("package main\nimport (\"fmt\"; c \"example.test/consumer\";d \"example.test/diagnostics\";r \"example.test/shared_runtime\")\nfunc main(){{for _, f:=range []func()*r.SdfValue{{c.{run},d.{count},d.{trace},c.{returned},d.{count},d.{trace},c.{failure},d.{count},d.{trace},c.{lifetime},d.{count},d.{trace},c.{trap},d.{count},d.{trace},c.{lifetime},d.{count},d.{trace}}}{{fmt.Println(r.SdfObserve(f))}}}}\n")).unwrap();
            String::from_utf8(
                good(
                    Command::new("go")
                        .args(["run", "."])
                        .env("GOWORK", "off")
                        .env("GOPROXY", "off")
                        .env(
                            "GOCACHE",
                            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/go-cache"),
                        )
                        .current_dir(driver)
                        .output()
                        .unwrap(),
                    root,
                )
                .stdout,
            )
            .unwrap()
        }
    }
}
