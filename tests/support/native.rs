use sdf_provenance::builder::{portable::*, *};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
fn build(c: &mut Command) {
    let out = c.output().expect("required native compiler unavailable");
    assert!(
        out.status.success(),
        "native build failed\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
fn run(c: &mut Command, dir: &Path) -> String {
    let mut child = c
        .stdout(fs::File::create(dir.join("stdout")).unwrap())
        .stderr(fs::File::create(dir.join("stderr")).unwrap())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s;
        }
        if start.elapsed() > Duration::from_secs(30) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("native fixture timed out: {}", dir.display())
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(
        status.success(),
        "native execution failed in {}: {}",
        dir.display(),
        fs::read_to_string(dir.join("stderr")).unwrap()
    );
    fs::read_to_string(dir.join("stdout")).unwrap()
}
pub fn verify(p: &TypeCheckedProgram, ids: &[FunctionInstance]) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = root.join("target/conformance");
    fs::create_dir_all(&output).unwrap();
    let expected = "true\n".repeat(ids.len());
    let rust_plan = capability::plan_rust(
        p,
        &capability::RustProfile::default(),
        p.instances()
            .filter(|(_, f)| matches!(f.implementation, Implementation::External(_)))
            .map(|(i, f)| {
                (
                    i.clone(),
                    capability::RustBinding::for_function(f, "test_shares").unwrap(),
                )
            })
            .collect(),
    )
    .unwrap();
    let rust = lowering::lower_rust(&rust_plan).unwrap();
    let main = ids
        .iter()
        .map(|i| format!("println!(\"{{}}\",{}());", rust.function_name(i).unwrap()))
        .collect::<String>();
    fs::write(
        output.join("main.rs"),
        format!("{}\nfn test_shares(a:SdfBytes,b:SdfBytes)->bool{{a.shares_backing(&b)}}\nfn main(){{{main}}}", rendering::render_rust(&rust)),
    )
    .unwrap();
    build(
        Command::new("rustc")
            .args(["--edition=2021", "-D", "warnings", "-C", "panic=unwind"])
            .arg(output.join("main.rs"))
            .arg("-o")
            .arg(output.join("rust")),
    );
    assert_eq!(
        run(&mut Command::new(output.join("rust")), &output),
        expected,
        "Rust"
    );
    for target in [Target::CSharp, Target::TypeScript, Target::Go] {
        let bindings = p
            .instances()
            .filter(|(_, f)| matches!(f.implementation, Implementation::External(_)))
            .map(|(i, f)| (i.clone(), Binding::for_function(f, "TestShares").unwrap()))
            .collect();
        let plan = plan(p, &Profile::new(target), bindings, Resources::new()).unwrap();
        let lowered = portable_lowering::lower(&plan).unwrap();
        let body = ids
            .iter()
            .map(|i| {
                let name = lowered.function_name(i).unwrap();
                match target {
                    Target::CSharp => format!("Console.WriteLine(SdfObserve({name}));"),
                    Target::TypeScript => format!("console.log(SdfObserve({name}));"),
                    Target::Go => format!("fmt.Println(SdfObserve({name}))\n"),
                }
            })
            .collect::<String>();
        let dir = output.join(format!("{target:?}"));
        fs::create_dir_all(&dir).unwrap();
        let provider=match target {
            Target::CSharp=>"public static partial class SdfProgram{public static SdfValue TestShares(SdfValue a,SdfValue b)=>SdfBool(SdfShares(a,b));}",
            Target::TypeScript=>"function TestShares(a:SdfValue,b:SdfValue):SdfValue{return SdfBool(SdfShares(a,b));}",
            Target::Go=>"func TestShares(a,b *SdfValue)*SdfValue{return SdfBool(SdfShares(a,b))}",
        };
        let source = format!("{}\n{provider}", rendering::render_portable(&lowered));
        let result = match target {
            Target::CSharp => {
                fs::write(dir.join("Program.cs"),format!("{source}\npublic static partial class SdfProgram{{public static void Main(){{{body}}}}}")).unwrap();
                fs::write(dir.join("fixture.csproj"),"<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net10.0</TargetFramework><Nullable>disable</Nullable><TreatWarningsAsErrors>true</TreatWarningsAsErrors></PropertyGroup></Project>").unwrap();
                fs::write(
                    dir.join("NuGet.Config"),
                    "<configuration><packageSources><clear /></packageSources></configuration>",
                )
                .unwrap();
                build(
                    Command::new("dotnet")
                        .args(["build", "--nologo", "--verbosity", "quiet"])
                        .current_dir(&dir)
                        .env("DOTNET_CLI_HOME", output.join("dotnet-home"))
                        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
                        .env("DOTNET_NOLOGO", "1"),
                );
                run(
                    Command::new("dotnet").arg(dir.join("bin/Debug/net10.0/fixture.dll")),
                    &dir,
                )
            }
            Target::TypeScript => {
                fs::write(dir.join("main.ts"), format!("{source}\n{body}")).unwrap();
                let compiler = std::env::var_os("PROVENANCE_TSC")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| {
                        root.join(
                            ".toolchains/builder-api/tooling/typescript/node_modules/typescript/bin/tsc",
                        )
                    });
                assert!(
                    compiler.is_file(),
                    "Set PROVENANCE_TSC to a TypeScript compiler JavaScript entrypoint"
                );
                build(
                    Command::new("node")
                        .arg(compiler)
                        .args([
                            "--strict",
                            "--noEmitOnError",
                            "--target",
                            "ES2020",
                            "--module",
                            "commonjs",
                        ])
                        .arg(dir.join("main.ts")),
                );
                run(Command::new("node").arg(dir.join("main.js")), &dir)
            }
            Target::Go => {
                fs::write(
                    dir.join("main.go"),
                    format!("{source}\nfunc main(){{{body}}}"),
                )
                .unwrap();
                build(
                    Command::new("go")
                        .args(["build", "-o"])
                        .arg(dir.join("program"))
                        .arg(dir.join("main.go"))
                        .env("GOTOOLCHAIN", "local")
                        .env("GOCACHE", output.join("go-cache")),
                );
                run(&mut Command::new(dir.join("program")), &dir)
            }
        };
        assert_eq!(result, expected, "{target:?}");
    }
}
