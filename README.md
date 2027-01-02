# Provenance

**Experimental. Breaking changes are expected.**

A small library for connecting values to the binary or text ranges they came
from. It is written as a **SDF Builder semantic module**: import its draft,
instantiate its token types, and use the normal Builder pipeline to produce
Rust, C#, TypeScript or Go. There is no separate handwritten Rust runtime engine.

Builder consumes the retained native custody package. Cliff and Climb consume
Builder; direct integration of this library's Location/Token APIs remains separate.

## Model

| Type | Meaning |
| --- | --- |
| `Position` | Zero-based byte offset, one-based line and Unicode-scalar column. |
| `TextRange` | Start and end text positions. |
| `Location` | Source snapshot key, half-open byte range `[start, end)`, optional text coordinates, and retained bytes from that range. |
| `Token<T>` | A caller-supplied value and an ordered list of source locations. |

`T` can be a token kind, decoded scalar, record, or other reusable Builder value.
The library neither parses nor decodes the result: a caller supplies it. Token
origins can contain multiple locations, including locations in different sources.
Order and duplicates are preserved. An empty origin list explicitly represents a
synthetic value with no claimed source.

`derive_token(previous, value)` changes the payload type/value and preserves the
previous token's source origins. This records **root-source lineage**, not the
sequence of transformations or parent-token identities. The optional custody library described below adds explicit element identities
and transformation relationships separately.

## Semantic operations

These signatures describe the imported Builder functions, not Rust host methods:

```text
binary_location(source, input, start, end) -> Outcome<Location, String>
text_location(source, input, start, end)   -> Outcome<Location, String>
text_position(input, offset)              -> Outcome<Position, String>
detach_location(location)                 -> Location
make_token<T>(value, origins)             -> Token<T>
derive_token<A, B>(previous, value)        -> Token<B>
```

`source` is a nonempty string identifying one immutable source snapshot. Inputs
are `RetainedBytes`; offsets are UInt64. Use a distinct key for every revision or
binary input. The caller owns key uniqueness and source immutability; there is no
registry that detects two different inputs presented under the same key.

Binary ranges accept arbitrary bytes. Empty ranges, including end-of-input, are
valid. Reversed/out-of-bounds ranges return an error rather than clipping or
wrapping. Text operations require valid UTF-8 and scalar boundaries. They support
LF and CRLF; an offset inside CRLF is rejected. A standalone CR is an ordinary
scalar. Columns count Unicode scalars, not bytes, grapheme clusters or display
cells; tabs count as one. No normalization or lossy decoding occurs.

Stable error strings for this version:

- `invalid-source-id`: empty snapshot key.
- `invalid-range`: reversed range or endpoint beyond input length.
- `invalid-utf8`: malformed UTF-8, including overlong encodings, surrogate code
  points, truncated sequences or values above U+10FFFF.
- `utf8-boundary`: endpoint inside a multibyte scalar.
- `crlf-interior`: endpoint between CR and LF.

Use the constructors for valid locations. The underlying Builder records are
inspectable data, not opaque proof objects; manually fabricated locations are
not revalidated by `make_token`, `derive_token` or `detach_location`. Native
providers must respect Builder's immutable value and retained-buffer contracts.
Token generics use Value parameters, so affine owned resources are not supported
as token payloads in this version.

## Retention and cost

Locations share the input backing. A two-byte location can retain a very large
input. `detach_location` copies just the visible bytes into independent backing,
preserving the source key and coordinates. Token derivation retains origin values;
it does not detach automatically. Keep or detach according to the consumer's
retention budget.

`text_position` scans the complete input to validate UTF-8 and find a coordinate.
`text_location` calls it for both endpoints. Successful text lookup is currently
O(input length), even for a tiny range. Do not use it as an unmeasured per-token
hot path for a large file: indexed source snapshots are a future optimization.
The implementation uses constant scanner state; target runtimes can still
allocate temporaries. There is no production throughput or memory guarantee yet.

## Use from a Chirp consumer

```rust
use sdf_provenance::{builder::*, library};

let provenance = library();
let consumer = ProgramBuilder::new(ModuleKey::new("my.consumer", "1")).finish();
let linked = Linker::new(consumer).import(provenance.draft).link()?;
let checked = linked.check()?;
# Ok::<(), Vec<Diagnostic>>(())
```

Build calls using the named symbols returned by `library()` and the ordinary
`ExprNode::Call` vocabulary. Use `location_type()` / `token_type(T)` for source
types; after linking, obtain final symbol IDs with `LinkedProgram::remap`.
Generic functions become checked concrete instances through consumer calls or
explicit `check_instances` requests. Source field symbols are exposed for ordinary
Builder field access. No renderer names or numeric symbol ordinals are API.

The [complete example](examples/emit.rs) locates `42` in `answer = 42`, associates
the numeric value with that location, imports the library and emits an executable:

```sh
cargo run --offline --example emit -- rust > target/example.rs
rustc --edition=2021 -C panic=unwind target/example.rs -o target/example
./target/example  # Ok(42)
cargo run --offline --example emit -- typescript > target/example.ts
# The same example accepts csharp and go.
```

## Independent library packages

Use `packaged_library()` and `library_key()` for the explicit library API
(`sdf.provenance@0.2.0`). The module-only `library()` entry point above remains
available during migration.

```rust
use sdf_provenance::{builder::*, library_key, packaged_library};
let linked = Linker::new_library(packaged_library()).link()?;
let checked = linked.check()?;
assert!(checked.library_context().interface(&library_key()).is_some());
# Ok::<(), Vec<Diagnostic>>(())
```

A compiled-only artifact producer selects concrete generic specializations before
emission. Alternatively, `template_package()` publishes make_token/derive_token
bodies and Token layout permission for consumer-owned payload types. Consumers
decode that package and call `admitted.with_templates(&package)` before linking;
ordinary semantic checking admits each concrete use.
Independent consumers acquire serialized descriptors/manifests and resolve
exports and members through admitted headers. They do not call `library()` to
recover producer implementations. Template bodies are an explicit separate input. The [Live 4 proof](docs/LIVE4.md) packages actual
provenance, diagnostics, a header-only reader and a consumer on all four targets,
including concrete token layout reuse, retained bytes, outcomes, foreign traps
and nested cleanup order across package boundaries. It uses local
native source packages; publication and binary-only transport are separate work.

## SONG source

[The core source](song/core.song) implements ranges and UTF-8 positions.
[The token source](song/token.song) supplies the open generic templates,
and [the custody source](song/custody.song) implements causal-ledger validation
and origin tracing. The public functions use
`in own` for Builder value parameters. The Rust package exposes byte inputs
through SONG's `RetainedBytes` carrier. Compile the two files together to emit
a Rust crate under `target/song-provenance/song_output`. The conformance
script also includes the token source and checks concrete token cases.

```sh
/path/to/song/target/debug/song build song/core.song song/custody.song \
  --target rust --output target/song-provenance
```

Run the native Rust conformance tests from this repository with a built
[SONG compiler](https://github.com/system-design-foundry/song/blob/main/QuickStart.md).

```sh
python3 scripts/verify-song.py /path/to/song/target/debug/song
```

The verification workflow uses a SONG compiler with structural records and
instantiates the open Token functions with concrete payloads. The Builder recipe and
its exact Chirp pin continue to supply the four-target packages and the
published generic template interface. The SONG build currently produces a
single Rust package using its own independently pinned CLIFF/Chirp toolchain.

## Development dependency

The generator uses Chirp’s canonical `chirp` 0.1.0 package at the exact pinned commit in
[dependencies/builder.json](dependencies/builder.json). This revision matches
the Builder used by SONG's active guarded compiler SDK. CLIFF and Climb keep
their independent dependency selections.
The library enables Chirp’s `linking` feature to construct reusable semantic libraries.
Output generation is optional: enable Provenance’s `output` feature to use Chirp’s
renderers and artifact planners. Tests and generation examples enable output through
a development dependency; ordinary library consumers do not pull in `chirp-output`.
The public `builder` reexport retains existing consumer imports.

Acquire it into the ignored `.toolchains/builder-api` cache before Cargo commands:

```sh
python3 scripts/acquire-builder.py
```

This clones the public Chirp repository, selects the exact commit, and acquires
the native Provenance seed included in that checkout. The retained seed breaks
the build cycle between Chirp and this recipe. Existing caches with another revision,
origin, or source edits are rejected without resetting them. No sibling checkout
is modified. For offline acquisition, pass `--source /path/to/chirp` and
`--provenance-assets /path/to/release-assets`; both inputs are validated against
the committed identities and hashes. Cargo.lock alone does not pin a path dependency.

```sh
python3 scripts/check-builder.py
cargo test --offline --all-targets
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
```

The conformance test requires rustc, .NET SDK 10/net10.0, Go, Node, and TypeScript.
It compiles and executes every case on all four targets; missing tools fail the
test instead of skipping it. Install the pinned TypeScript compiler with
`npm ci --prefix .toolchains/builder-api/tooling/typescript`. Tests and retained
package verification use that compiler through Node. Set `PROVENANCE_TSC` to
another compiler JavaScript entrypoint if necessary. No network downloads run
during tests. Compiler homes and native build files stay under this repository's
`target/` directory.

## Scope

The existing embedded `source-provenance` library informed the half-open ranges,
immutable snapshot identity and UTF-8 coordinate rules. This implementation is
new Builder code, not a copy of that library. It deliberately excludes source
registries, report rendering, native graph persistence formats, edit tracking,
mapped binary address spaces, bit ranges and consumer integration. The custody
extension below adds artifact relationships and transitive origin queries. See [the initial design](docs/DESIGN.md) for the next gates.

## Optional chain of custody

`custody_library()` adds a separate Builder-native semantic library. The existing
Location/Token APIs and their ordered root origins are unchanged. Its records are:

| Type | Meaning |
| --- | --- |
| `ElementRef` | Artifact, revision and element identity; no process address or compiler preorder ordinal. |
| `Relation` | An explicit role and a parent element reference. |
| `Entry` | Element identity/kind, zero or more source locations, and ordered relations. |

Use `make_element_ref`, `make_relation`, `make_entry`, `validate`, `trace_origins`,
`trace_authored` and `trace_construction` through the exported symbol handles in
`CustodyLibrary.functions`. `trace_authored` follows `emitted_from` and `derived_from`;
`trace_construction` follows `emitted_from`, `constructed_at` and `transformed_by`.
The general query accepts an explicit role list. It preserves traversal order and
repeated contributors; it does not merge locations into invented source spans.

Entries form a causal ledger: each parent must appear earlier, and complete element
identities must be unique. This rejects missing/forward parents and cycles. Revision
is part of identity; the same element label in another revision is a different node.
Empty ledgers and entries without origins are valid. Constructors validate identities;
`validate` checks entry/link ceilings and graph structure. Queries return typed
errors for unknown elements, malformed graphs, step exhaustion or origin exhaustion,
with no partial success. The worklist is iterative and introduces no recursive call
chain. Graph validation/lookup and immutable worklist updates are correctness-first
baselines, not indexed or production-performance claims. Each query currently
validates the complete graph before its traversal budget applies.

For retained packages, `custody_library_at(recipe_git)` qualifies the custody
library identity with its committed recipe hash. The convenience `custody_library()`
uses experimental `0.1.0` for source-level examples; it is not a release promise.
The unchanged core library keeps its established `sdf.provenance@0.2.0` identity.

Builder's `Origin::provenance(ProvenanceRef { artifact, revision, element })`
attaches a reference to a custody record. `Origin::caller()` captures a distinct
Rust construction site. Source nodes supplied by Cliff/Climb can therefore remain
authoritative for user navigation, with implementation sites retained through
separate relations. Consumers own source snapshot lookup and graph collection;
actual Cliff/Climb integration and IDE/runtime debugger transport are not yet done.
Location bytes remain visible excerpts, not a complete source registry.

## Retained generated libraries

The `generated/` directory contains Rust, C#, TypeScript and Go native packages and
shared runtimes. They are **generated through Builder; do not edit them by hand**.
Source notices identify the producer and Builder Git commits. Builder's generated
file indexes cover package/runtime files, and the root manifest hashes every output.
The initial public snapshot includes packages generated by an earlier producer.
Run `python3 scripts/generate.py --check-retained` to verify the retained files
against their manifest from a fresh clone. Subsequent generation uses a committed
recipe and the current Chirp pin. Generic Token bodies/layout permissions
remain available in `generated/templates.sdf.json` for consumer-owned payloads.

```sh
python3 scripts/generate.py --check-retained
python3 scripts/verify-generated.py
```

To regenerate from current sources, run `python3 scripts/check-builder.py`, then
`python3 scripts/generate.py` and `python3 scripts/generate.py --check`. Commit
source changes before regenerating. After regeneration, an unchanged recipe
continues to use its recorded source commit after artifact commits. The generation check detects
changed inputs, modified/missing/extra outputs and metadata drift. Regeneration
refuses to overwrite manual output edits. Native verification copies packages into
`target/`, compiles all four independently, exercises their public native APIs and
checks source-map ranges. It never leaves build files in the committed tree.
The generated receipt records the prior seed's lock alongside the producer and
Builder revisions. Updating the generator does not replace Builder's pinned seed
or change Cliff/Climb dependencies. Publishing a replacement seed is separate work.

Source maps are optional generated metadata. Rust retains nested Located syntax;
C#/TypeScript/Go currently expose item-level origins. Byte positions account for
notices and are half-open UTF-8 offsets. Projection/provider text has no invented
source mapping. Mapped origin references survive IR serialization; preserving them
in a compiler does not require embedding them in release output or runtime values.

The first retained native generation is a bootstrap seed. It does not claim that a
previous generated Provenance runtime recorded its build. Subsequent generations
can acquire an established artifact using its Git inputs and output digests.
See [contribution rules](CONTRIBUTING.md); publication/release versioning stays separate.

The canonical Chirp Cargo package is at the acquired repository root; no `v2/`
source directory is selected. When deliberately upgrading a pin, move an older
cache aside before acquisition so its original source remains available. Do not
reset or edit an existing verified dependency checkout to make it match a new pin.

## License

Copyright 2026 Robert J Love.

Project source code is licensed under the [Apache License, Version 2.0](LICENSE).
Third-party components are subject to their own license terms.

## Native library packaging

The System Design Forge release tooling stages this repository's verified
generated source for crates.io, NuGet, Go, and npm. Core Diag consumes the
matching Provenance package and shares its location types. The packaging step
writes a separate release tree, preserving the exact generated bootstrap source.
[Native library release process](docs/native-package-release.md)
