use provenance::*;
fn id(name: &str) -> ElementRef {
    make_element_ref("fixture".into(), "git-a".into(), name.into()).unwrap()
}
fn link(role: &str, parent: ElementRef) -> Relation {
    make_relation(role.into(), parent).unwrap()
}
fn entry(name: &str, locations: Vec<Location>, relations: Vec<Relation>) -> Entry {
    make_entry(id(name), "node".into(), locations, relations).unwrap()
}
fn main() {
    let mut input = b"42 / 99".to_vec();
    let a = binary_location("input@git-a".into(), input.clone(), 0, 2).unwrap();
    let b = binary_location("input@git-a".into(), input.clone(), 5, 7).unwrap();
    let rust = binary_location("adapter@git-tool".into(), b"build".to_vec(), 0, 5).unwrap();
    let graph = vec![
        entry("a", vec![a.clone()], vec![]),
        entry("b", vec![b.clone()], vec![]),
        entry("rust", vec![rust], vec![]),
        entry("ast-a", vec![], vec![link("derived_from", id("a"))]),
        entry("ast-b", vec![], vec![link("derived_from", id("b"))]),
        entry(
            "ir-a",
            vec![],
            vec![
                link("derived_from", id("ast-a")),
                link("constructed_at", id("rust")),
            ],
        ),
        entry(
            "ir-b",
            vec![],
            vec![
                link("derived_from", id("ast-b")),
                link("constructed_at", id("rust")),
            ],
        ),
        entry("out-a", vec![], vec![link("emitted_from", id("ir-a"))]),
        entry("out-b", vec![], vec![link("emitted_from", id("ir-b"))]),
    ];
    assert!(validate(graph.clone(), 9, 8).unwrap());
    for (name, start) in [("out-a", 0), ("out-b", 5)] {
        let r = trace_authored(graph.clone(), id(name), 20, 10).unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].start, start);
        let c = trace_construction(graph.clone(), id(name), 20, 10).unwrap();
        assert_eq!(c[0].source, "adapter@git-tool");
    }
    assert_eq!(
        trace_authored(graph.clone(), id("out-a"), 1, 10).unwrap_err(),
        "trace-limit"
    );
    assert_eq!(
        trace_authored(graph.clone(), id("out-a"), 20, 0).unwrap_err(),
        "origin-limit"
    );
    let mut other = id("a");
    other.revision = "git-other".into();
    assert_eq!(
        trace_authored(graph.clone(), other, 20, 10).unwrap_err(),
        "unknown-element"
    );
    let mut duplicate = graph.clone();
    duplicate.push(graph[0].clone());
    assert_eq!(
        validate(duplicate, 20, 20).unwrap_err(),
        "duplicate-element"
    );
    let cycle = vec![entry("a", vec![], vec![link("derived_from", id("a"))])];
    assert_eq!(validate(cycle, 20, 20).unwrap_err(), "parent-not-earlier");
    assert!(validate(vec![], 0, 0).unwrap());
    assert!(
        trace_authored(vec![entry("none", vec![], vec![])], id("none"), 1, 0)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        make_element_ref("".into(), "r".into(), "e".into()).unwrap_err(),
        "invalid-identity"
    );
    input[0] = 0;
    assert_eq!(a.bytes, b"42");
    let mut first = trace_authored(graph.clone(), id("out-a"), 20, 10).unwrap();
    first[0].bytes[0] = 0;
    assert_eq!(
        trace_authored(graph, id("out-a"), 20, 10).unwrap()[0].bytes,
        b"42"
    );
    println!("custody-ok");
}
