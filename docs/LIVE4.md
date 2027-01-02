# Live 4: independent library builds

The boundary proof uses the actual provenance recipe, an intentionally small
Builder-authored diagnostics fixture, a reader fixture and a consumer fixture. Diagnostics is a
proof library, not a released diagnostics product. CLIFF and Climb remain separate
migration decisions.

Provenance's new `packaged_library()` exposes `sdf.provenance@0.2.0` with ten
explicit exports: Position, TextRange, Location, Token, binary_location,
text_location, text_position, detach_location, make_token and derive_token.
Members are resolved through the owning exported type. The original `library()`
module entry point and `sdf.provenance@0.1.0` identity are preserved for existing
source consumers; the two identities must not be mixed as interchangeable types.
Both entry points use the same semantic recipe. There is no second native engine.

## Build and acquisition protocol

Run `cargo test --offline --test live4`. All four installed native toolchains are
required. Generated evidence stays beneath `target/live4`, outside Git.

1. A fresh generator process checks the provenance library and emits its native
   artifact, descriptor-bearing manifest and shared runtime. It publishes an explicit template package containing make_token, derive_token
   and Token layout permission; no token instances are precompiled.
2. A separate diagnostics generator receives an isolated acquisition directory
   containing provenance's artifact.json and templates.json. It admits exact dependencies,
   resolves exports/members through headers, and emits Diagnostic with a
   Token<DiagnosticPayload> field and a report function returning Outcome<Diagnostic, String>.
3. A separate reader generator receives only provenance and diagnostics manifests,
   with no template bodies. Its inspect(Diagnostic) function reads the caller-owned
   payload and retained bytes through Token<DiagnosticPayload>. It emits no type
   exports, reusing the concrete native layout realized by diagnostics.
4. A fresh consumer generator receives all three artifact.json files and the
   published template package. Full producer drafts, non-generic scanner bodies,
   generated native source and native host implementations are absent from its
   semantic inputs. It uses ordinary calls, nominal fields, matches and Using.
5. The native build driver acquires the generated local source packages, compiles
   shared runtime, provenance, diagnostics, reader and consumer separately, and links a
   native executable. Cargo paths, C# project references, local TypeScript package
   links and Go module replacements provide offline dependency acquisition.

The ignored `package_stage` test is a subprocess entry point, invoked explicitly
by the ordinary Live 4 test for all sixteen generator stages; it is not skipped
coverage. Provider sources remain native build inputs under the default local
package build policy. This gate proves independent compilation from **published contracts and selected
templates**, not registry publication or binary-only native package transport. Registry
acquisition, signatures, licensing and release policy remain outside this gate.

## Observations

Each target must produce the same literal observations, asserted by the native
harness after each operation. Every acquisition receives a monotonically increasing
ID; the native observer records the IDs released, not just a total.

| Operation | Result | Cumulative releases | New release IDs, in order |
| --- | --- | --- | --- |
| Consumer normal completion calling diagnostics.report | true | 2 | 2, 1 |
| Consumer early return calling diagnostics.report | true | 4 | 4, 3 |
| Outcome error through provenance, diagnostics and consumer | true | 6 | 6, 5 |
| Diagnostics-created backing inspected by header-only reader | true | 7 | 7 |
| Trap in diagnostics while consumer owns an outer session | trap | 9 | 9, 8 |
| Successful reader call after recovering from the trap | true | 10 | 10 |

The first two booleans check `α\r\n🙂z` range [4,8): snapshot identity,
exclusive byte endpoints, line 2 columns 1–2, retained emoji bytes, a consumer-owned
DiagnosticPayload containing code 42, origin-preserving derivation to String,
shared backing and explicit detachment. Diagnostics.report owns an inner session
and returns from its Using scope; the consumer owns the outer session. The third
boolean checks `invalid-range` transported through both returning scopes. Exact
release traces catch missing, duplicated, wrongly ordered or delayed releases.

The lifetime case passes a Diagnostic returned by diagnostics.sample to the
independently compiled reader. The sample's local input has gone out of scope;
the reader still sees payload code 42 and retained emoji bytes. Its semantic
acquisition directory contains only two manifests, asserted by the test. This
exercises concrete generic layout reuse without source templates on every target.

The divide-by-zero is generated inside diagnostics.foreign_trap, with an inner
Using session. It crosses the native library call into the consumer's outer Using
scope before the native driver catches it. A sentinel acquisition immediately
after the foreign call must remain unreachable. Both release IDs and the observed
trap are required. A subsequent successful lifetime/reader call checks execution
after recovery and releases one further session.

Only the fixture's native session allocator/release-order observer and backing identity
observer are host providers. Location scanning, validation, token construction,
derivation, diagnostics composition and consumer checks are Builder semantic nodes.
Each native package imports the same versioned runtime. Consumers receive no foreign
host bindings and do not infer native names or member ordinals.

The original 90-case four-target conformance suite remains required alongside this
boundary proof. Exact header acquisition tests also cover absent packages and
unavailable revisions; Builder's Live 2/3 suites cover contract/ABI drift, missing
specializations and incompatible runtime identities. The package does not promise
unmeasured performance improvements: text scans still validate the full input.

## Architectural review fixes (2026-10-08)

The earlier proof precompiled builtin token instances and therefore did not prove
consumer-owned payloads. The producer now publishes `template_package()` separately
from its compiled artifact. Diagnostics admits those templates, defines its own
public DiagnosticPayload, and specializes Token<DiagnosticPayload>. The original
provenance library has no dependency on diagnostics. The downstream consumer uses
the concrete layout provided by diagnostics and specializes derive_token for
DiagnosticPayload → String locally. Private consumer payloads are additionally
covered in Builder's four-target template fixture.

Templates are intentional implementation distribution, not merely headers. Only
selected public generic bodies and layout permissions are included; scanning and
other non-generic operations remain compiled native imports. Native manifest format
2 records the concrete realizing artifact while preserving original semantic owner
identity. Interface format 1 and runtime ABI 1 remain unchanged.
