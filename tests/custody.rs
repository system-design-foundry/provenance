mod support;
use sdf_provenance::{builder::*, custody_library, packaged_library, packaged_symbols};
use support::*;
fn sequence(item: Type, values: Vec<Expr>) -> Expr {
    e(ExprNode::Sequence { item, values })
}
#[test]
fn custody_views_identity_limits_and_optional_origins_execute_on_all_four_targets() {
    let c = custody_library();
    let core = packaged_symbols();
    let mut cases = Cases::new();
    let reference = |artifact: &str, revision: &str, id: &str| {
        c.element.value(vec![
            ("artifact", text(artifact)),
            ("revision", text(revision)),
            ("element", text(id)),
        ])
    };
    let relation = |role: &str, parent: Expr| {
        c.relation
            .value(vec![("role", text(role)), ("parent", parent)])
    };
    let loc = |snapshot: &str, start: u64, data: &[u8]| {
        e(ExprNode::Record {
            ty: core.location_type(),
            fields: vec![
                (core.location_source.id.clone(), text(snapshot)),
                (core.location_start.id.clone(), n(start)),
                (core.location_end.id.clone(), n(start + data.len() as u64)),
                (
                    core.location_text.id.clone(),
                    e(ExprNode::None(core.text_range_type())),
                ),
                (core.location_bytes.id.clone(), bytes(data)),
            ],
        })
    };
    let a = reference("input.cliff", "git-a", "cst.1");
    let b = reference("input.cliff", "git-a", "cst.2");
    let old = reference("input.cliff", "git-old", "cst.1");
    let rust = reference("adapter.rs", "git-tool", "call.1");
    let ast_a = reference("ast", "git-a", "node.1");
    let ast_b = reference("ast", "git-a", "node.2");
    let ir_a = reference("builder", "git-a", "node.1");
    let ir_b = reference("builder", "git-a", "node.2");
    let output_a = reference("output.ts", "git-out", "range.1");
    let output_b = reference("output.ts", "git-out", "range.2");
    let la = loc("input.cliff@git-a", 3, b"42");
    let lb = loc("input.cliff@git-a", 9, b"99");
    let lr = loc("adapter.rs@git-tool", 200, b"build");
    let entry = |element: Expr, locations: Vec<Expr>, links: Vec<Expr>| {
        c.entry.value(vec![
            ("element", element),
            ("kind", text("element")),
            ("locations", sequence(core.location_type(), locations)),
            ("relations", sequence(c.relation.ty(), links)),
        ])
    };
    let values = vec![
        entry(a.clone(), vec![la.clone()], vec![]),
        entry(b.clone(), vec![lb.clone()], vec![]),
        entry(rust.clone(), vec![lr.clone()], vec![]),
        entry(
            ast_a.clone(),
            vec![],
            vec![relation("derived_from", a.clone())],
        ),
        entry(
            ast_b.clone(),
            vec![],
            vec![relation("derived_from", b.clone())],
        ),
        entry(
            ir_a.clone(),
            vec![],
            vec![
                relation("derived_from", ast_a.clone()),
                relation("constructed_at", rust.clone()),
            ],
        ),
        entry(
            ir_b.clone(),
            vec![],
            vec![
                relation("derived_from", ast_b.clone()),
                relation("constructed_at", rust.clone()),
            ],
        ),
        entry(
            output_a.clone(),
            vec![],
            vec![relation("emitted_from", ir_a.clone())],
        ),
        entry(
            output_b.clone(),
            vec![],
            vec![relation("emitted_from", ir_b.clone())],
        ),
    ];
    let graph = sequence(c.entry.ty(), values.clone());
    let mut push = |name: &str, value: Expr, expected: Result<Expr, &str>| {
        let f = cases.sym(name);
        let tested = cases.outcome(value, expected);
        cases.add(f, block(tested));
    };
    for (name, query, wanted, expected) in [
        ("authored_a", "trace_authored", output_a.clone(), la.clone()),
        ("authored_b", "trace_authored", output_b.clone(), lb.clone()),
        (
            "construction_a",
            "trace_construction",
            output_a.clone(),
            lr.clone(),
        ),
        (
            "construction_b",
            "trace_construction",
            output_b.clone(),
            lr.clone(),
        ),
    ] {
        push(
            name,
            call(
                &c.functions[query],
                vec![],
                vec![graph.clone(), wanted, n(20), n(10)],
            ),
            Ok(sequence(core.location_type(), vec![expected])),
        );
    }
    push(
        "valid",
        call(
            &c.functions["validate"],
            vec![],
            vec![graph.clone(), n(9), n(8)],
        ),
        Ok(boolean(true)),
    );
    for (name, max_entries, max_links, error) in [
        ("entry_limit", 8, 8, "entry-limit"),
        ("link_limit", 9, 7, "link-limit"),
    ] {
        push(
            name,
            call(
                &c.functions["validate"],
                vec![],
                vec![graph.clone(), n(max_entries), n(max_links)],
            ),
            Err(error),
        );
    }
    for (name, wanted, steps, origins, error) in [
        ("revision_is_identity", old, 20, 10, "unknown-element"),
        ("step_limit", output_a.clone(), 3, 10, "trace-limit"),
        ("origin_limit", output_a.clone(), 20, 0, "origin-limit"),
    ] {
        push(
            name,
            call(
                &c.functions["trace_authored"],
                vec![],
                vec![graph.clone(), wanted, n(steps), n(origins)],
            ),
            Err(error),
        );
    }
    let mut duplicate = values.clone();
    duplicate.push(values[0].clone());
    push(
        "duplicate",
        call(
            &c.functions["validate"],
            vec![],
            vec![sequence(c.entry.ty(), duplicate), n(20), n(20)],
        ),
        Err("duplicate-element"),
    );
    let forward = sequence(
        c.entry.ty(),
        vec![
            entry(a.clone(), vec![], vec![relation("derived_from", b.clone())]),
            entry(b.clone(), vec![], vec![]),
        ],
    );
    push(
        "forward",
        call(
            &c.functions["validate"],
            vec![],
            vec![forward, n(20), n(20)],
        ),
        Err("parent-not-earlier"),
    );
    let cycle = sequence(
        c.entry.ty(),
        vec![entry(
            a.clone(),
            vec![],
            vec![relation("derived_from", a.clone())],
        )],
    );
    push(
        "cycle",
        call(&c.functions["validate"], vec![], vec![cycle, n(20), n(20)]),
        Err("parent-not-earlier"),
    );
    push(
        "empty_graph",
        call(
            &c.functions["validate"],
            vec![],
            vec![sequence(c.entry.ty(), vec![]), n(0), n(0)],
        ),
        Ok(boolean(true)),
    );
    let empty = sequence(c.entry.ty(), vec![entry(a.clone(), vec![], vec![])]);
    push(
        "synthetic",
        call(
            &c.functions["trace_authored"],
            vec![],
            vec![empty, a.clone(), n(1), n(0)],
        ),
        Ok(sequence(core.location_type(), vec![])),
    );
    let mut merge = values;
    merge.push(entry(
        reference("builder", "git-a", "merged"),
        vec![],
        vec![
            relation("derived_from", ast_b),
            relation("derived_from", ast_a.clone()),
            relation("derived_from", ast_a),
        ],
    ));
    push(
        "ordered_multiple_and_duplicate_origins",
        call(
            &c.functions["trace_authored"],
            vec![],
            vec![
                sequence(c.entry.ty(), merge),
                reference("builder", "git-a", "merged"),
                n(20),
                n(10),
            ],
        ),
        Ok(sequence(core.location_type(), vec![lb, la.clone(), la])),
    );
    for (name, args) in [
        ("empty_artifact", vec![text(""), text("rev"), text("node")]),
        ("empty_revision", vec![text("a"), text(""), text("node")]),
        ("empty_element", vec![text("a"), text("rev"), text("")]),
    ] {
        push(
            name,
            call(&c.functions["make_element_ref"], vec![], args),
            Err("invalid-identity"),
        );
    }
    let funcs = cases.functions;
    let linked = Linker::new(cases.draft)
        .import_library(packaged_library())
        .import_library(c.draft)
        .link()
        .unwrap();
    let ids = funcs
        .iter()
        .map(|f| FunctionInstance::monomorphic(linked.remap(&f.id).unwrap().clone()))
        .collect::<Vec<_>>();
    let checked = linked.check().unwrap();
    support::native::verify(&checked, &ids);
}
