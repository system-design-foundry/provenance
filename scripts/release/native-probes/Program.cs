using System;
using System.Text;
using core_diag;
using provenance;
using provenance_runtime;
using Diag = core_diag.Api;
using Prov = provenance.Api;

var bytes = Encoding.UTF8.GetBytes("é\r\nsecond");
if (Prov.TextPosition(bytes, 1).IsOk || Prov.TextPosition(bytes, 3).IsOk)
    throw new Exception("Accepted an invalid UTF-8 or CRLF boundary.");
var location = Prov.TextLocation("source@1", bytes, 0, 2);
if (!location.IsOk) throw new Exception(location.Error);
var element = Prov.MakeElementRef("artifact", "1", "node");
if (!element.IsOk) throw new Exception(element.Error);
var entry = Prov.MakeEntry(element.Value, "token", new[] { location.Value }, Array.Empty<Relation>());
if (!entry.IsOk) throw new Exception(entry.Error);
var trace = Prov.TraceAuthored(new[] { entry.Value }, element.Value, 1, 1);
if (!trace.IsOk || trace.Value!.Length != 1) throw new Exception("Unexpected provenance trace.");
var primary = new SdfPresence<Location>(true, location.Value);
var message = Diag.MakeMessage("example", default, Array.Empty<MessageArg>());
var diagnostic = Diag.MakeDiagnostic("error", default, message, primary,
    Array.Empty<Label>(), Array.Empty<Message>(), Array.Empty<SuggestedFix>());
var set = Diag.MakeDiagnosticSet(new[] { diagnostic });
var snapshots = new[] { Diag.MakeSourceSnapshot("source@1", bytes) };
var human = Diag.RenderHuman(set, snapshots);
if (!human.IsOk || human.Value != "error: example\n  --> source@1:1:1\n  | é")
    throw new Exception("Unexpected human rendering: " + human.Value);
var json = Diag.RenderJson(set, snapshots);
if (!json.IsOk || !json.Value!.Contains("\"source_line\":\"é\""))
    throw new Exception("Unexpected JSON rendering: " + json.Value);
var malformed = Diag.RenderHuman(set, new[] { Diag.MakeSourceSnapshot("source@1", new byte[] { 0xff, 0xff }) });
if (malformed.IsOk || malformed.Error != "invalid-utf8")
    throw new Exception("Accepted a malformed snapshot.");
