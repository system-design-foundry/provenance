package main

import (
	"strings"

	diag "{{core_diag}}"
	rt "{{provenance_runtime}}"
	prov "{{provenance}}"
)

func main() {
	bytes := []byte("é\r\nsecond")
	if prov.TextPosition(bytes, 1).IsOk || prov.TextPosition(bytes, 3).IsOk {
		panic("accepted an invalid UTF-8 or CRLF boundary")
	}
	location := prov.TextLocation("source@1", bytes, 0, 2)
	if !location.IsOk {
		panic(location.Error)
	}
	element := prov.MakeElementRef("artifact", "1", "node")
	if !element.IsOk {
		panic(element.Error)
	}
	entry := prov.MakeEntry(element.Value, "token", []prov.Location{location.Value}, nil)
	if !entry.IsOk {
		panic(entry.Error)
	}
	trace := prov.TraceAuthored([]prov.Entry{entry.Value}, element.Value, 1, 1)
	if !trace.IsOk || len(trace.Value) != 1 {
		panic("unexpected provenance trace")
	}
	message := diag.MakeMessage("example", rt.SdfPresence[string]{}, nil)
	primary := rt.SdfPresence[prov.Location]{Present: true, Value: location.Value}
	diagnostic := diag.MakeDiagnostic("error", rt.SdfPresence[string]{}, message, primary, nil, nil, nil)
	set := diag.MakeDiagnosticSet([]diag.Diagnostic{diagnostic})
	snapshots := []diag.SourceSnapshot{diag.MakeSourceSnapshot("source@1", bytes)}
	human := diag.RenderHuman(set, snapshots)
	if !human.IsOk || human.Value != "error: example\n  --> source@1:1:1\n  | é" {
		panic("unexpected human rendering: " + human.Value)
	}
	json := diag.RenderJson(set, snapshots)
	if !json.IsOk || !strings.Contains(json.Value, "\"source_line\":\"é\"") {
		panic("unexpected JSON rendering: " + json.Value)
	}
	malformed := diag.RenderHuman(set, []diag.SourceSnapshot{
		diag.MakeSourceSnapshot("source@1", []byte{0xff, 0xff}),
	})
	if malformed.IsOk || malformed.Error != "invalid-utf8" {
		panic("accepted a malformed snapshot")
	}
}
