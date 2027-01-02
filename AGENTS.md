# Provenance library

Read README.md and docs/DESIGN.md before changing the library.

Keep runtime behavior in ordinary Builder v2 semantic nodes. Do not add a second
handwritten host implementation or renderer-specific construction hints. Keep
binary byte ranges and derived UTF-8 text coordinates distinct; preserve immutable
snapshot identity, explicit retention/detachment, and ordered token origins.

Acquire the canonical Builder revision in dependencies/builder.json with
scripts/acquire-builder.py and verify it with scripts/check-builder.py. Its
isolated .toolchains/builder-api cache must match the exact pin; never reset a
sibling development checkout or modify Cliff/Climb dependencies as part of library work.

Run formatting, strict Clippy, doc tests, and the four-target conformance test.
Missing native compilers must fail rather than silently skip validation. Native test/build files belong under target. The user explicitly requires
reproducible native packages under generated/ to be committed. Produce them only
through scripts/generate.py using exact committed Git inputs; never patch generated
source. Verify generation and all four native packages before the artifact commit.

Keep product/API docs, generated native packages and active fixtures in Git.
Do not commit per-run reports, execution plans or progress journals. Use ignored
`.work/` or `target/` for tracking; `docs/WORKING-MATERIAL.md` identifies the private
archive of earlier work. Technical documentation should describe behavior and
contracts rather than append chronological progress entries.
