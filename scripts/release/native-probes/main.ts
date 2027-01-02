import * as diag from "{{core_diag}}";
import * as prov from "{{provenance}}";

const bytes = new Uint8Array([195, 169, 13, 10, 115, 101, 99, 111, 110, 100]);
if (prov.textPosition(bytes, 1n).kind !== "err" || prov.textPosition(bytes, 3n).kind !== "err")
  throw new Error("Accepted an invalid UTF-8 or CRLF boundary.");
const location = prov.textLocation("source@1", bytes, 0n, 2n);
if (location.kind !== "ok") throw new Error(location.error);
const element = prov.makeElementRef("artifact", "1", "node");
if (element.kind !== "ok") throw new Error(element.error);
const entry = prov.makeEntry(element.value, "token", [location.value], []);
if (entry.kind !== "ok") throw new Error(entry.error);
const trace = prov.traceAuthored([entry.value], element.value, 1n, 1n);
if (trace.kind !== "ok" || trace.value.length !== 1)
  throw new Error("Unexpected provenance trace.");
const message = diag.makeMessage("example", { kind: "none" }, []);
const diagnostic = diag.makeDiagnostic("error", { kind: "none" }, message,
  { kind: "some", value: location.value }, [], [], []);
const set = diag.makeDiagnosticSet([diagnostic]);
const snapshots = [diag.makeSourceSnapshot("source@1", bytes)];
const human = diag.renderHuman(set, snapshots);
if (human.kind !== "ok" || human.value !== "error: example\n  --> source@1:1:1\n  | é")
  throw new Error("Unexpected human rendering.");
const json = diag.renderJson(set, snapshots);
if (json.kind !== "ok" || !json.value.includes('"source_line":"é"'))
  throw new Error("Unexpected JSON rendering.");
const malformed = diag.renderHuman(set,
  [diag.makeSourceSnapshot("source@1", new Uint8Array([0xff, 0xff]))]);
if (malformed.kind !== "err" || malformed.error !== "invalid-utf8")
  throw new Error("Accepted a malformed snapshot.");
