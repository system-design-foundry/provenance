package main

import (
	"fmt"
	p "provenance"
	r "provenance_runtime"
)

func take[T any](v r.SdfResult[T, string]) T {
	if !v.IsOk {
		panic(v.Error)
	}
	return v.Value
}
func check(v bool) {
	if !v {
		panic("check failed")
	}
}
func id(n string) p.ElementRef       { return take(p.MakeElementRef("fixture", "git-a", n)) }
func link(role, n string) p.Relation { return take(p.MakeRelation(role, id(n))) }
func entry(n string, locs []p.Location, links []p.Relation) p.Entry {
	return take(p.MakeEntry(id(n), "node", locs, links))
}
func main() {
	input := []byte("42 / 99")
	a := take(p.BinaryLocation("input@git-a", input, 0, 2))
	b := take(p.BinaryLocation("input@git-a", input, 5, 7))
	rust := take(p.BinaryLocation("adapter@git-tool", []byte("build"), 0, 5))
	none := []p.Location{}
	empty := []p.Relation{}
	g := []p.Entry{entry("a", []p.Location{a}, empty), entry("b", []p.Location{b}, empty), entry("rust", []p.Location{rust}, empty), entry("ast-a", none, []p.Relation{link("derived_from", "a")}), entry("ast-b", none, []p.Relation{link("derived_from", "b")}), entry("ir-a", none, []p.Relation{link("derived_from", "ast-a"), link("constructed_at", "rust")}), entry("ir-b", none, []p.Relation{link("derived_from", "ast-b"), link("constructed_at", "rust")}), entry("out-a", none, []p.Relation{link("emitted_from", "ir-a")}), entry("out-b", none, []p.Relation{link("emitted_from", "ir-b")})}
	check(take(p.Validate(g, 9, 8)))
	for i, n := range []string{"out-a", "out-b"} {
		v := take(p.TraceAuthored(g, id(n), 20, 10))
		check(len(v) == 1 && v[0].Start == uint64(i*5))
		check(take(p.TraceConstruction(g, id(n), 20, 10))[0].Source == "adapter@git-tool")
	}
	check(p.TraceAuthored(g, id("out-a"), 1, 10).Error == "trace-limit")
	check(p.TraceAuthored(g, id("out-a"), 20, 0).Error == "origin-limit")
	check(p.TraceAuthored(g, take(p.MakeElementRef("fixture", "git-other", "a")), 20, 10).Error == "unknown-element")
	check(p.Validate(append(append([]p.Entry{}, g...), g[0]), 20, 20).Error == "duplicate-element")
	check(p.Validate([]p.Entry{entry("a", none, []p.Relation{link("derived_from", "a")})}, 20, 20).Error == "parent-not-earlier")
	check(take(p.Validate([]p.Entry{}, 0, 0)))
	check(len(take(p.TraceAuthored([]p.Entry{entry("none", none, empty)}, id("none"), 1, 0))) == 0)
	check(p.MakeElementRef("", "r", "e").Error == "invalid-identity")
	input[0] = 0
	check(a.Bytes[0] == 52)
	first := take(p.TraceAuthored(g, id("out-a"), 20, 10))
	first[0].Bytes[0] = 0
	check(take(p.TraceAuthored(g, id("out-a"), 20, 10))[0].Bytes[0] == 52)
	fmt.Println("custody-ok")
}
