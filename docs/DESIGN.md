# Initial design and integration boundary

## Organizing principle

One location describes a contiguous range in a caller-identified immutable source
snapshot. A token pairs a resulting value with zero or more such locations.
Binary and text locations share byte coordinates; text adds a derived coordinate
projection. This keeps provenance independent of lexer kinds, AST shapes and
codec schemas, while preserving a precise relationship to the original bytes.

The library is ordinary SDF Builder data. `library()` creates declarations,
functions and exports; consumers link, specialize, check, negotiate a target and
lower through Builder. Runtime scans, validation, slicing and payload construction
are semantic nodes. No target-specific source snippets implement library behavior.
Only the executable example and test harness add native entrypoints. The tests'
backing-identity service observes sharing at the native boundary.

Locations retain only the visible view in their value shape, but the view owns a
reference to the original backing. Detaching is explicit. Source labels are
snapshot identities supplied by the caller, not file paths implicitly resolved
through the filesystem. Same spelling with different input is a caller contract
violation; a future registry can enforce it without changing coordinate meaning.

The source coordinate of the end is exclusive, just like the byte end. For `α\r\n🙂z`,
byte range `[4,8)` identifies the emoji, from line 2 column 1 to line 2 column 2.
Byte offsets 1, 5, 6 and 7 are inside scalars; 3 is inside CRLF. All are rejected
as text endpoints. Binary locations still allow those offsets.

## Lineage scope

`derive_token` preserves ordered root locations while replacing a payload. It
does not assert that the payload was computed correctly, append a transformation
record, or store a parent ID. Multiple origins are explicit inputs to `make_token`;
there is no inferred hull across files and no implicit deduplication. Caller-owned
values remain generic and reusable, including nominal records and outcomes.

A full graph of derivations is intentionally separate. This is sufficient to
answer “which source ranges did this token come from?” without introducing graph
storage, cycle handling, role vocabularies or serialization. It does not answer
“which transformation steps produced this token?”

## Validation

The conformance suite imports the module through the public Builder linker,
instantiates generics, and executes generated Rust/C#/TypeScript/Go programs.
Expected Unicode positions come from an independent Rust char-index oracle;
malformed UTF-8 cases are also checked against `std::str::from_utf8`. Binary range
expectations are literal. The suite tests empty/EOF ranges, integer limits,
CRLF-interior rejection, Unicode scalar columns, payload type changes, ordered
multiple origins, synthetic tokens, sharing and explicit detachment.

Target-native provider behavior remains a trusted Builder boundary. The module's
location functions declare trapping effects conservatively for checked arithmetic
and byte access; expected malformed user input is returned as an Outcome error.
Target allocation failure/limits are not a new recoverable error vocabulary.

## Before consumer adoption

1. Preserve the exact published Builder revision in `dependencies/builder.json`
   and verify the isolated cache before generation. Establish independent CI
   before treating the recipe as a distributable package.
2. Confirm CLIFF's token/capture source snapshot contract and Climb's physical byte
   range contract. Neither consumer dependency or runtime changes in this work.
3. Profile realistic workloads. Full-input text scanning for every endpoint is a
   simple correct baseline, not a suitable default for large parser workloads.
   A validated snapshot with a reusable line/character index is the likely next
   addition, subject to memory and retention budgets. Do not push cache/index
   mechanics into consumer-generated semantic recipes.
4. Decide whether direct root origins suffice for each consumer. Add explicit
   parentage or transformation history only for demonstrated needs.
5. Define serialization/versioning and licensing before any public release; none
   is selected by this initial private development repository.

The current ABI is experimental. Builder symbol IDs are deterministic within module
revision `sdf.provenance@0.1.0`; changing its recipe requires a module revision
change before mixing independently stored drafts. Consumers should use symbol
handles and linker remapping, never generated identifiers or field ordinals.

## Live 4 packaging adoption

The new explicit library entry point uses `sdf.provenance@0.2.0`; its source module
is derived from that library key and the `core` module path. The legacy module
recipe keeps its original identity. The dependency pin explicitly advances from
`ead19c0` to `f6f6fba` (Live 3 implementation `4887d01` plus Live 4
completion documentation), with the added descriptor codec dependencies
recorded in Cargo.lock. This is development wiring, not a CLIFF/Climb pin change.

See [LIVE4.md](LIVE4.md) for the independently generated diagnostics/consumer
proof, exact acquisition inputs, native packaging policy and remaining release
boundaries. The existing runtime behavior and performance limitations are unchanged.

## Consumer-owned payloads after review

The explicit `template_package()` distribution separates selected generic token
bodies/layout permissions from compiled non-generic provenance functions. Consumers
admit the exact headers plus templates, then specialize through the normal Builder
checker. A native concrete realization can belong to diagnostics or another consumer
without changing the template's semantic owner. Downstream libraries reuse that
layout; private payload instances stay local. There is no reverse dependency from
provenance to the consumer's payload type. The development pin advances explicitly
to Builder `86dd2a2` for this support and grouping-independent artifact imports.
Native manifests use format 2; the library's semantic recipe remains unchanged.

## Chain-of-custody extension and committed generation — 2026-10-13

The user's current direction supersedes the initial exclusion of derivation graphs
and the old prohibition on committed native outputs. The core range/token recipe
is preserved; a separate custody recipe adds qualified element references, ordered
role relationships, causal-ledger validation and iterative origin queries. It does
not add a parallel handwritten host engine or decorate every decoded payload.

Source ancestry (`derived_from`, `emitted_from`) is independently queryable from
construction/rule history (`constructed_at`, `transformed_by`). Custom role labels
are allowed. Locations may be absent. Source snapshot identity remains a caller
contract; node IDs are qualified by artifact/revision and do not infer ranges.
Parent-before-child ordering expresses custody, not semantic AST reference edges.
Source text registries, persisted native graph codecs, indexed lookup, edit tracking,
real Cliff/Climb adapters and debugger integration remain separate capabilities.

Retained custody packages use the producer Git hash as their library revision;
legacy core identity remains unchanged. Builder accepts out-of-line provenance
references and captured construction-site origins, preserving both metadata kinds
through normal checking/linking/serialization. Optional source maps expose existing
lowering precision. Provenance uses those APIs for generated notices, file indexes
and native output, with Builder pinned to its new committed implementation.

Source and artifacts are separate commits. `scripts/generate.py` verifies the
recorded Builder checkout and committed producer input bytes, emits through the
registry, records exact output hashes, and checks byte reproduction. It does not
silently build from working-tree recipes or overwrite edited generated output.
Artifacts are marked inline where their formats permit it and indexed otherwise;
Git attributes and contributor instructions identify the whole retained directory.
The first retained generation is explicitly a seed, not a claim of prior-runtime
self-description. The canonical Builder-backed generator consumes that published
seed through Builder's own lock. Its receipt records the prior artifact identity
and hashes; regenerating the producer does not replace the seed in Builder or
change consumer pins. Source recipes use canonical `chirp` 0.1.0 from an
isolated exact-commit cache, rather than a mutable sibling checkout.
