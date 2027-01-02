//! Produce committed native packages; all language behavior enters the registry.
use sdf_provenance::{
    builder::{language::*, naming::*, *},
    custody_library_at, library_key, packaged_library, template_package,
};
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() != 3 {
        return Err("expected OUTPUT PRODUCER_GIT BUILDER_GIT".into());
    }
    let root = PathBuf::from(&args[0]);
    let custody = custody_library_at(&args[1]);
    let core = packaged_library();
    let linked = Linker::new_library(custody.draft.clone())
        .import_library(core.clone())
        .link()
        .map_err(|e| format!("{e:?}"))?;
    let checked = linked.check().map_err(|e| format!("{e:?}"))?;
    let mut surface = SurfaceIntent::default();
    for lib in [&core, &custody.draft] {
        for item in &lib.exports {
            let path = &item.path;
            let symbol = &item.symbol;
            let label = path.last().unwrap();
            let declaration = lib
                .modules
                .iter()
                .flat_map(|m| &m.program.types)
                .find(|d| d.symbol.id == *symbol);
            let function = lib
                .modules
                .iter()
                .flat_map(|m| &m.program.functions)
                .find(|f| f.symbol.id == *symbol);
            let export = ExportId::new(lib.key.clone(), path.clone());
            if declaration.is_some_and(|d| d.parameters.is_empty()) {
                surface.types.push(TypeIntent {
                    export,
                    label: label.clone(),
                });
            } else if function.is_some_and(|f| f.type_parameters.is_empty()) {
                surface
                    .functions
                    .push(FunctionIntent::new(export, label.clone()));
            }
        }
    }
    let registry = BackendRegistry::with_builtins();
    for name in ["rust", "csharp", "typescript", "go"] {
        let mut request = GenerationRequest::new(
            BackendId::new(format!("sdf/{name}"))?,
            PackageIdentity::new("provenance", "provenance"),
            PackageIdentity::new("provenance_runtime", "provenance_runtime"),
            vec![library_key(), custody.draft.key.clone()],
        );
        request.surface = Some(surface.clone());
        request.source_maps = true;
        request.generated = Some(GeneratedNotice {
            producer: "Provenance".into(),
            producer_revision: args[1].clone(),
            builder_revision: args[2].clone(),
            regenerate: "python3 scripts/generate.py".into(),
        });
        let package = registry
            .generate(&checked, &request)
            .map_err(|e| format!("{name}: {e:?}"))?;
        for (folder, files) in [
            ("provenance", package.files),
            ("provenance_runtime", package.runtime_files),
        ] {
            for file in files {
                let path = root.join(name).join(folder).join(file.path);
                fs::create_dir_all(path.parent().unwrap())?;
                fs::write(path, file.contents)?;
            }
        }
    }
    let templates = template_package().map_err(|e| format!("{e:?}"))?;
    fs::write(root.join("templates.sdf.json"), templates.to_json()?)?;
    Ok(())
}
