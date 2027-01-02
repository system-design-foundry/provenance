# Native Provenance and Core Diag packages

The native release pipeline creates Rust crates, .NET 10 assemblies and NuGet
packages, Go modules, and TypeScript declarations with compiled JavaScript.
The packages can be built and installed with their native toolchains. Core Diag
uses the matching Provenance package, so a consumer can pass location values
between them directly.

| Ecosystem | Builder package names | SONG package names |
| --- | --- | --- |
| Cargo | `sdf-provenance`, `sdf-core-diag` | `sdf-provenance-song`, `sdf-core-diag-song` |
| NuGet | `Sdf.Provenance`, `Sdf.CoreDiag` | `Sdf.Provenance.Song`, `Sdf.CoreDiag.Song` |
| npm | `@sdf/provenance`, `@sdf/core-diag` | `@sdf/provenance-song`, `@sdf/core-diag-song` |
| Go | `github.com/system-design-foundry/{provenance,core-diag}/dist/go/builder` | `github.com/system-design-foundry/{provenance,core-diag}/dist/go/song` |

These are release coordinates. Install using an exact version once it is
available from the corresponding registry or Go proxy.

### Build and verify a Builder release candidate

Run from the directory containing the `provenance` and `core-diag` checkouts. Use Python 3.11+, Rust 1.95, .NET 10,
Go 1.26, Node 22, npm, and TypeScript 5.9.3. Set `TSC` to the absolute path
of the TypeScript compiler's `bin/tsc` JavaScript entry point.

```sh
(cd provenance && python3 scripts/check-builder.py && python3 scripts/generate.py --check)
(cd core-diag && python3 scripts/check-dependencies.py)
mkdir -p .work
work=$(mktemp -d "$PWD/.work/native-release.XXXXXX")
cargo run --offline --locked --manifest-path core-diag/Cargo.toml --example generate -- \
  "$PWD/provenance/generated" "$work/core-diag-generated"
python3 provenance/scripts/release/stage_native_libraries.py \
  --provenance provenance/generated --core-diag "$work/core-diag-generated" \
  --producer builder --version 0.1.0 --output "$work/candidate"
python3 provenance/scripts/release/verify_native_libraries.py \
  "$work/candidate" --tsc "$TSC" --artifacts "$work/artifacts"
```

For a new recipe checkout, run the dependency acquisition commands in each
repository's README and fetch its locked Cargo dependencies before the offline
generation step. The verifier packages the candidate into isolated Cargo,
NuGet, npm, and Go feeds. It then builds and runs independent consumers that
pass a Provenance location into Core Diag, exercise invalid UTF-8 and CRLF
positions, and verify human and JSON rendering.

The private SONG build uses `tools/generate-native-libraries.py` with a pinned,
portable-interface-enabled compiler. It exports linked C#, Go, and TypeScript
inputs plus a private receipt. Stage the native source directories with
`--producer song --target csharp --target go --target typescript` for a partial
candidate. A full SONG release requires the separately linked Rust target to pass
the same validation. Keep the private receipt and compiler artifacts in the
SONG build environment.

### Release verified sources

1. Review the candidate's native source and license. Commit each staged
   `<repository>/dist` tree in its named repository. Commit the candidate's
   `release.json` as `provenance/dist/<producer>-release.json`.
2. Confirm registry name ownership, review public Git history and release
   assets, and make the two source repositories public. Run **Verify native
   library release** using the two exact source commit SHAs. It checks out the
   candidate anonymously and uploads verified archives with SHA-256 checksums.
3. Publish each ecosystem in dependency order. Publish the shared runtime,
   then Provenance, then Core Diag. Go uses directory-prefixed tags such as
   `dist/go/builder-runtime/v0.1.0` and `dist/go/builder/v0.1.0`. Both tags in
   the Provenance repository point at its verified commit. The Core Diag tag
   points at its corresponding verified commit. Keep already published versions
   immutable and retry missing uploads from the same candidate.
4. Install the exact published versions from public feeds in fresh consumer
   projects and rerun the package probes before announcing availability.
