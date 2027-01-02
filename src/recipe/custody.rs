//! Optional custody graphs, expressed entirely in ordinary Builder semantics.
use super::*;
use chirp::libraries::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Record {
    pub symbol: Symbol,
    pub fields: BTreeMap<String, Symbol>,
}
impl Record {
    pub fn ty(&self) -> Type {
        Type::Named(self.symbol.id.clone())
    }
    pub fn get(&self, value: Expr, name: &str) -> Expr {
        field(value, &self.fields[name])
    }
    pub fn value(&self, values: Vec<(&str, Expr)>) -> Expr {
        rec(
            self.ty(),
            values
                .into_iter()
                .map(|(name, value)| (&self.fields[name], value))
                .collect(),
        )
    }
}
#[derive(Clone, Debug)]
pub struct CustodyLibrary {
    pub draft: LibraryDraft,
    pub element: Record,
    pub relation: Record,
    pub entry: Record,
    pub functions: BTreeMap<String, Symbol>,
}
pub fn custody_key() -> LibraryKey {
    LibraryKey::new("sdf.provenance.custody", "0.1.0")
}
#[track_caller]
fn alloc(s: &mut Symbols, label: &str) -> Symbol {
    s.allocate(label, Origin::caller())
}
fn declare(s: &mut Symbols, name: &str, fields: Vec<(&str, Type)>) -> (Record, TypeDeclaration) {
    let symbol = alloc(s, name);
    let members = fields
        .iter()
        .map(|(name, _)| ((*name).to_string(), alloc(s, name)))
        .collect::<BTreeMap<_, _>>();
    let declaration = record_type(
        &symbol,
        vec![],
        fields
            .into_iter()
            .map(|(name, ty)| (&members[name], ty))
            .collect(),
    );
    (
        Record {
            symbol,
            fields: members,
        },
        declaration,
    )
}
fn index(value: Expr, at: Expr) -> Expr {
    e(ExprNode::SequenceIndex {
        value,
        index: at,
        policy: IndexPolicy::Checked,
    })
}
fn len(value: Expr) -> Expr {
    e(ExprNode::SequenceLength(value))
}
fn bind(s: &Symbol, value: Expr, mutable: bool) -> Statement {
    st(StatementNode::Bind {
        symbol: s.clone(),
        value,
        mutability: if mutable {
            Mutability::Mutable
        } else {
            Mutability::Immutable
        },
    })
}
fn assign(s: &Symbol, value: Expr) -> Statement {
    st(StatementNode::Assign {
        place: s.place(),
        value,
    })
}
fn unit(statements: Vec<Statement>) -> Block {
    Block {
        origin: o("custody"),
        statements,
        value: None,
    }
}
fn yes(c: Expr, body: Vec<Statement>) -> Statement {
    branch(c, unit(body), unit(vec![]))
}
fn ret(f: &Symbol, value: Expr) -> Statement {
    st(StatementNode::Return {
        function: f.id.clone(),
        value,
    })
}
fn some(value: Expr) -> Expr {
    e(ExprNode::Match {
        value,
        arms: vec![
            Arm {
                pattern: Pattern::Some,
                binding: None,
                body: block(e(ExprNode::Literal(Literal::Bool(true)))),
            },
            Arm {
                pattern: Pattern::None,
                binding: None,
                body: block(e(ExprNode::Literal(Literal::Bool(false)))),
            },
        ],
    })
}
fn empty(t: Type) -> Expr {
    e(ExprNode::Sequence {
        item: t,
        values: vec![],
    })
}
fn concat(s: &mut Symbols, name: &str, item: Type) -> Function {
    let f = alloc(s, name);
    let a = alloc(s, "left");
    let b = alloc(s, "right");
    let i = alloc(s, "index");
    fun(
        &f,
        vec![
            parameter(&a, Type::sequence(item.clone())),
            parameter(&b, Type::sequence(item.clone())),
        ],
        Type::sequence(item.clone()),
        block(e(ExprNode::SequenceGenerate {
            item,
            count: op(Primitive::CheckedAdd, len(a.read()), len(b.read())),
            index: i.clone(),
            body: block(choose(
                op(Primitive::Less, i.read(), len(a.read())),
                index(a.read(), i.read()),
                index(
                    b.read(),
                    op(Primitive::CheckedSubtract, i.read(), len(a.read())),
                ),
            )),
        })),
    )
}
impl CustodyLibrary {
    fn same(&self, a: Expr, b: Expr) -> Expr {
        and(
            and(
                eq(
                    self.element.get(a.clone(), "artifact"),
                    self.element.get(b.clone(), "artifact"),
                ),
                eq(
                    self.element.get(a.clone(), "revision"),
                    self.element.get(b.clone(), "revision"),
                ),
            ),
            eq(
                self.element.get(a, "element"),
                self.element.get(b, "element"),
            ),
        )
    }
    fn invalid(&self, v: Expr) -> Expr {
        or(
            or(
                eq(self.element.get(v.clone(), "artifact"), text("")),
                eq(self.element.get(v.clone(), "revision"), text("")),
            ),
            eq(self.element.get(v, "element"), text("")),
        )
    }
}
/// Core source/location and custody remain separate semantic libraries. Existing
/// Token<T> payloads and root-origin behavior are unchanged.
pub fn custody_library() -> CustodyLibrary {
    custody_library_at("0.1.0")
}
/// Retained artifacts qualify custody definitions with their committed recipe Git ID.
pub fn custody_library_at(revision: &str) -> CustodyLibrary {
    let key = LibraryKey::new("sdf.provenance.custody", revision);
    let path = ModulePath::root();
    let module = key.module_key(&path);
    let mut s = Symbols::new(module.clone());
    let base = packaged_library();
    let location = Type::Named(
        base.export_symbol(&ExportId::new(library_key(), ["Location"]))
            .unwrap()
            .clone(),
    );
    let (element, ed) = declare(
        &mut s,
        "ElementRef",
        vec![
            ("artifact", Type::String),
            ("revision", Type::String),
            ("element", Type::String),
        ],
    );
    let (relation, rd) = declare(
        &mut s,
        "Relation",
        vec![("role", Type::String), ("parent", element.ty())],
    );
    let (entry, vd) = declare(
        &mut s,
        "Entry",
        vec![
            ("element", element.ty()),
            ("kind", Type::String),
            ("locations", Type::sequence(location.clone())),
            ("relations", Type::sequence(relation.ty())),
        ],
    );
    let mut c = CustodyLibrary {
        draft: LibraryBuilder::new(key.clone()).finish(),
        element,
        relation,
        entry,
        functions: BTreeMap::new(),
    };
    for name in [
        "make_element_ref",
        "make_relation",
        "make_entry",
        "validate",
        "trace_origins",
        "find_index",
        "join_refs",
        "join_locations",
        "contains_role",
        "trace_authored",
        "trace_construction",
    ] {
        c.functions.insert(name.into(), alloc(&mut s, name));
    }
    let mut p = ProgramBuilder::new(module)
        .declaration(ed)
        .declaration(rd)
        .declaration(vd);
    let mut join_refs = concat(&mut s, "join_refs", c.element.ty());
    join_refs.symbol = c.functions["join_refs"].clone();
    p = p.function(join_refs);
    let mut join_locations = concat(&mut s, "join_locations", location.clone());
    join_locations.symbol = c.functions["join_locations"].clone();
    p = p.function(join_locations);
    // Constructor validation does not pretend to verify source snapshots or transforms.
    for name in ["make_element_ref", "make_relation", "make_entry"] {
        let f = &c.functions[name];
        let r = match name {
            "make_element_ref" => &c.element,
            "make_relation" => &c.relation,
            _ => &c.entry,
        };
        let types = match name {
            "make_element_ref" => vec![
                ("artifact", Type::String),
                ("revision", Type::String),
                ("element", Type::String),
            ],
            "make_relation" => vec![("role", Type::String), ("parent", c.element.ty())],
            _ => vec![
                ("element", c.element.ty()),
                ("kind", Type::String),
                ("locations", Type::sequence(location.clone())),
                ("relations", Type::sequence(c.relation.ty())),
            ],
        };
        let params = types
            .iter()
            .map(|(name, ty)| parameter(&alloc(&mut s, name), ty.clone()))
            .collect::<Vec<_>>();
        let values = types
            .iter()
            .zip(&params)
            .map(|((name, _), p)| (*name, p.symbol.read()))
            .collect::<Vec<_>>();
        let value = r.value(values);
        let invalid = match name {
            "make_element_ref" => c.invalid(value.clone()),
            "make_relation" => or(
                eq(params[0].symbol.read(), text("")),
                c.invalid(params[1].symbol.read()),
            ),
            _ => or(
                c.invalid(params[0].symbol.read()),
                eq(params[1].symbol.read(), text("")),
            ),
        };
        p = p.function(fun(
            f,
            params,
            Type::outcome(r.ty(), Type::String),
            BlockBuilder::new(o("custody constructor"))
                .statement(guard(f, invalid, "invalid-identity", r.ty()))
                .yield_(ok(value)),
        ));
    }
    // Lookup compares the complete artifact/revision/element identity.
    let f = &c.functions["find_index"];
    let entries = alloc(&mut s, "entries");
    let wanted = alloc(&mut s, "wanted");
    let end = alloc(&mut s, "end");
    let cursor = alloc(&mut s, "cursor");
    let loop_label = alloc(&mut s, "lookup");
    p = p.function(fun(
        f,
        vec![
            parameter(&entries, Type::sequence(c.entry.ty())),
            parameter(&wanted, c.element.ty()),
            parameter(&end, u64t()),
        ],
        Type::option(u64t()),
        BlockBuilder::new(o("lookup"))
            .statement(yes(
                op(Primitive::Greater, end.read(), len(entries.read())),
                vec![ret(f, e(ExprNode::None(u64t())))],
            ))
            .statement(bind(&cursor, n(0), true))
            .statement(st(StatementNode::While {
                label: loop_label,
                condition: op(Primitive::Less, cursor.read(), end.read()),
                body: unit(vec![
                    yes(
                        c.same(
                            c.entry.get(index(entries.read(), cursor.read()), "element"),
                            wanted.read(),
                        ),
                        vec![ret(f, e(ExprNode::Some(cursor.read())))],
                    ),
                    add(&cursor, n(1)),
                ]),
            }))
            .yield_(e(ExprNode::None(u64t()))),
    ));
    // Role selection is open: consumers can introduce additional relation roles.
    let f = &c.functions["contains_role"];
    let roles = alloc(&mut s, "roles");
    let role = alloc(&mut s, "role");
    let i = alloc(&mut s, "index");
    let label = alloc(&mut s, "roles");
    p = p.function(fun(
        f,
        vec![
            parameter(&roles, Type::sequence(Type::String)),
            parameter(&role, Type::String),
        ],
        Type::Bool,
        BlockBuilder::new(o("roles"))
            .statement(bind(&i, n(0), true))
            .statement(st(StatementNode::While {
                label,
                condition: op(Primitive::Less, i.read(), len(roles.read())),
                body: unit(vec![
                    yes(
                        eq(index(roles.read(), i.read()), role.read()),
                        vec![ret(f, e(ExprNode::Literal(Literal::Bool(true))))],
                    ),
                    add(&i, n(1)),
                ]),
            }))
            .yield_(e(ExprNode::Literal(Literal::Bool(false)))),
    ));
    p = p.function(validate(&c, &mut s));
    p = p.function(trace(&c, &mut s, location.clone()));
    for (name, roles) in [
        ("trace_authored", vec!["emitted_from", "derived_from"]),
        (
            "trace_construction",
            vec!["emitted_from", "constructed_at", "transformed_by"],
        ),
    ] {
        let f = &c.functions[name];
        let entries = alloc(&mut s, "entries");
        let element = alloc(&mut s, "element");
        let steps = alloc(&mut s, "max_steps");
        let origins = alloc(&mut s, "max_origins");
        p = p.function(fun(
            f,
            vec![
                parameter(&entries, Type::sequence(c.entry.ty())),
                parameter(&element, c.element.ty()),
                parameter(&steps, u64t()),
                parameter(&origins, u64t()),
            ],
            Type::outcome(Type::sequence(location.clone()), Type::String),
            block(call(
                &c.functions["trace_origins"],
                vec![],
                vec![
                    entries.read(),
                    element.read(),
                    e(ExprNode::Sequence {
                        item: Type::String,
                        values: roles.iter().map(|r| text(r)).collect(),
                    }),
                    steps.read(),
                    origins.read(),
                ],
            )),
        ));
    }

    let mut library = LibraryBuilder::new(key)
        .dependency(library_key())
        .module(path, p.finish());
    for r in [&c.element, &c.relation, &c.entry] {
        library = library.export([r.symbol.label.clone()], r.symbol.id.clone());
    }
    for name in [
        "make_element_ref",
        "make_relation",
        "make_entry",
        "validate",
        "trace_origins",
        "trace_authored",
        "trace_construction",
    ] {
        library = library.export([name], c.functions[name].id.clone());
    }
    c.draft = library.finish();
    c
}
fn validate(c: &CustodyLibrary, s: &mut Symbols) -> Function {
    let f = &c.functions["validate"];
    let entries = alloc(s, "entries");
    let max_entries = alloc(s, "max_entries");
    let max_links = alloc(s, "max_links");
    let count = alloc(s, "links");
    let i = alloc(s, "index");
    let v = alloc(s, "make_entry");
    let refs = alloc(s, "relations");
    let j = alloc(s, "relation_index");
    let link = alloc(s, "link");
    let outer = alloc(s, "entries_loop");
    let inner = alloc(s, "relations_loop");
    let fail = |condition, code| guard(f, condition, code, Type::Bool);
    let mut body = vec![
        bind(&v, index(entries.read(), i.read()), false),
        fail(
            or(
                c.invalid(c.entry.get(v.read(), "element")),
                eq(c.entry.get(v.read(), "kind"), text("")),
            ),
            "invalid-identity",
        ),
        fail(
            some(call(
                &c.functions["find_index"],
                vec![],
                vec![entries.read(), c.entry.get(v.read(), "element"), i.read()],
            )),
            "duplicate-element",
        ),
        bind(&refs, c.entry.get(v.read(), "relations"), false),
        fail(
            op(
                Primitive::Greater,
                len(refs.read()),
                op(Primitive::CheckedSubtract, max_links.read(), count.read()),
            ),
            "link-limit",
        ),
        add(&count, len(refs.read())),
        bind(&j, n(0), true),
    ];
    body.push(st(StatementNode::While {
        label: inner,
        condition: op(Primitive::Less, j.read(), len(refs.read())),
        body: unit(vec![
            bind(&link, index(refs.read(), j.read()), false),
            fail(
                eq(c.relation.get(link.read(), "role"), text("")),
                "invalid-role",
            ),
            fail(
                e(ExprNode::Primitive {
                    operation: Primitive::BooleanNot,
                    operands: vec![some(call(
                        &c.functions["find_index"],
                        vec![],
                        vec![
                            entries.read(),
                            c.relation.get(link.read(), "parent"),
                            i.read(),
                        ],
                    ))],
                }),
                "parent-not-earlier",
            ),
            add(&j, n(1)),
        ]),
    }));
    body.push(add(&i, n(1)));
    fun(
        f,
        vec![
            parameter(&entries, Type::sequence(c.entry.ty())),
            parameter(&max_entries, u64t()),
            parameter(&max_links, u64t()),
        ],
        Type::outcome(Type::Bool, Type::String),
        BlockBuilder::new(o("validate graph"))
            .statement(fail(
                op(Primitive::Greater, len(entries.read()), max_entries.read()),
                "entry-limit",
            ))
            .statement(bind(&count, n(0), true))
            .statement(bind(&i, n(0), true))
            .statement(st(StatementNode::While {
                label: outer,
                condition: op(Primitive::Less, i.read(), len(entries.read())),
                body: unit(body),
            }))
            .yield_(ok(e(ExprNode::Literal(Literal::Bool(true))))),
    )
}
fn trace(c: &CustodyLibrary, s: &mut Symbols, location: Type) -> Function {
    let f = &c.functions["trace_origins"];
    let entries = alloc(s, "entries");
    let wanted = alloc(s, "wanted");
    let roles = alloc(s, "roles");
    let max_steps = alloc(s, "max_steps");
    let max_origins = alloc(s, "max_origins");
    let pending = alloc(s, "pending");
    let output = alloc(s, "origins");
    let steps = alloc(s, "steps");
    let found = alloc(s, "found");
    let current = alloc(s, "make_entry");
    let parents = alloc(s, "parents");
    let links = alloc(s, "relations");
    let i = alloc(s, "index");
    let link = alloc(s, "make_relation");
    let label = alloc(s, "trace");
    let children = alloc(s, "relations");
    let tail = alloc(s, "tail_index");
    let result = Type::sequence(location.clone());
    let body = BlockBuilder::new(o("resolve ancestry"))
        .statement(bind(&current, index(entries.read(), found.read()), false))
        .statement(guard(
            f,
            op(
                Primitive::Greater,
                len(c.entry.get(current.read(), "locations")),
                op(
                    Primitive::CheckedSubtract,
                    max_origins.read(),
                    len(output.read()),
                ),
            ),
            "origin-limit",
            result.clone(),
        ))
        .statement(assign(
            &output,
            call(
                &c.functions["join_locations"],
                vec![],
                vec![output.read(), c.entry.get(current.read(), "locations")],
            ),
        ))
        .statement(bind(
            &links,
            c.entry.get(current.read(), "relations"),
            false,
        ))
        .statement(bind(&parents, empty(c.element.ty()), true))
        .statement(bind(&i, n(0), true))
        .statement(st(StatementNode::While {
            label: children,
            condition: op(Primitive::Less, i.read(), len(links.read())),
            body: unit(vec![
                bind(&link, index(links.read(), i.read()), false),
                yes(
                    call(
                        &c.functions["contains_role"],
                        vec![],
                        vec![roles.read(), c.relation.get(link.read(), "role")],
                    ),
                    vec![assign(
                        &parents,
                        call(
                            &c.functions["join_refs"],
                            vec![],
                            vec![
                                parents.read(),
                                e(ExprNode::Sequence {
                                    item: c.element.ty(),
                                    values: vec![c.relation.get(link.read(), "parent")],
                                }),
                            ],
                        ),
                    )],
                ),
                add(&i, n(1)),
            ]),
        }))
        .statement(assign(
            &pending,
            call(
                &c.functions["join_refs"],
                vec![],
                vec![
                    parents.read(),
                    e(ExprNode::SequenceGenerate {
                        item: c.element.ty(),
                        count: op(Primitive::CheckedSubtract, len(pending.read()), n(1)),
                        index: tail.clone(),
                        body: block(index(
                            pending.read(),
                            op(Primitive::CheckedAdd, tail.read(), n(1)),
                        )),
                    }),
                ],
            ),
        ))
        .finish();
    let lookup = e(ExprNode::Match {
        value: call(
            &c.functions["find_index"],
            vec![],
            vec![
                entries.read(),
                index(pending.read(), n(0)),
                len(entries.read()),
            ],
        ),
        arms: vec![
            Arm {
                pattern: Pattern::Some,
                binding: Some(found),
                body,
            },
            Arm {
                pattern: Pattern::None,
                binding: None,
                body: unit(vec![ret(f, err("unknown-element", result.clone()))]),
            },
        ],
    });
    let check = call(
        &c.functions["validate"],
        vec![],
        vec![entries.read(), len(entries.read()), u64max()],
    );
    let checked = unwrap_or_return(f, check, result.clone(), s);
    fun(
        f,
        vec![
            parameter(&entries, Type::sequence(c.entry.ty())),
            parameter(&wanted, c.element.ty()),
            parameter(&roles, Type::sequence(Type::String)),
            parameter(&max_steps, u64t()),
            parameter(&max_origins, u64t()),
        ],
        Type::outcome(result.clone(), Type::String),
        BlockBuilder::new(o("trace graph"))
            .statement(st(StatementNode::Discard(checked)))
            .statement(bind(
                &pending,
                e(ExprNode::Sequence {
                    item: c.element.ty(),
                    values: vec![wanted.read()],
                }),
                true,
            ))
            .statement(bind(&output, empty(location), true))
            .statement(bind(&steps, n(0), true))
            .statement(st(StatementNode::While {
                label,
                condition: op(Primitive::Greater, len(pending.read()), n(0)),
                body: unit(vec![
                    guard(
                        f,
                        op(Primitive::GreaterEqual, steps.read(), max_steps.read()),
                        "trace-limit",
                        result,
                    ),
                    add(&steps, n(1)),
                    st(StatementNode::Eval(lookup)),
                ]),
            }))
            .yield_(ok(output.read())),
    )
}
fn u64max() -> Expr {
    n(u64::MAX)
}
