# Contributing

Edit the Builder recipes under `src/` and their proving tests. Files under
`generated/` are committed, reproducible artifacts: do not patch them by hand.
Generated Rust, C#, TypeScript and Go source has a `DO NOT EDIT` notice supplied by
Builder. `GENERATED.sdf.json` indexes each package and its runtime; the root
`manifest.json` records exact Git inputs and every output digest. `.gitattributes`
marks the entire generated tree for GitHub's generated-file presentation.

After validating and committing source changes, run:

```sh
python3 scripts/acquire-builder.py
python3 scripts/check-builder.py
python3 scripts/generate.py
python3 scripts/generate.py --check
python3 scripts/verify-generated.py
```

Commit the resulting generated tree as a separate artifact checkpoint. A generated
artifact commit can follow its recipe commit: regeneration keeps the recorded
recipe hash when its inputs are unchanged. A hand edit, missing/extra output or
changed generation input fails the check. No timestamps or working-tree recipes
are silently presented as immutable Git builds.

Generic Token APIs remain explicit published templates in
`generated/templates.sdf.json`; consumer-owned payloads specialize through Builder.
The first retained native generation is the bootstrap seed. A later Builder or
Provenance generation can acquire it as an exact pinned input. Source publication,
release numbering and remote artifact distribution are separate decisions.
