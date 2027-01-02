pub mod custody;
use chirp::*;

/// Public semantic symbols. IDs are stable within this versioned module recipe.
/// After linking, resolve IDs through `LinkedProgram::remap`.
#[derive(Clone, Debug)]
pub struct Library {
    pub draft: DraftProgram,
    pub position: Symbol,
    pub position_offset: Symbol,
    pub position_line: Symbol,
    pub position_column: Symbol,
    pub text_range: Symbol,
    pub text_start: Symbol,
    pub text_end: Symbol,
    pub location: Symbol,
    pub location_source: Symbol,
    pub location_start: Symbol,
    pub location_end: Symbol,
    pub location_text: Symbol,
    pub location_bytes: Symbol,
    pub token: Symbol,
    pub token_value: Symbol,
    pub token_origins: Symbol,
    pub binary_location: Symbol,
    pub text_location: Symbol,
    pub text_position: Symbol,
    pub detach_location: Symbol,
    pub make_token: Symbol,
    pub derive_token: Symbol,
}
impl Library {
    pub fn location_type(&self) -> Type {
        Type::Named(self.location.id.clone())
    }
    pub fn position_type(&self) -> Type {
        Type::Named(self.position.id.clone())
    }
    pub fn text_range_type(&self) -> Type {
        Type::Named(self.text_range.id.clone())
    }
    pub fn token_type(&self, value: Type) -> Type {
        Type::Apply {
            template: self.token.id.clone(),
            arguments: vec![value],
        }
    }
}
fn o(label: &str) -> Origin {
    Origin::Synthetic(format!("provenance: {label}"))
}
fn sym(s: &mut Symbols, name: &str) -> Symbol {
    s.allocate(name, o(name))
}
fn e(node: ExprNode<Expr, Block>) -> Expr {
    Expr::new(o("expression"), node)
}
fn n(value: u64) -> Expr {
    e(ExprNode::Literal(Literal::Unsigned {
        value: value.into(),
        width: IntegerWidth::W64,
    }))
}
fn text(value: &str) -> Expr {
    e(ExprNode::Literal(Literal::String(value.into())))
}
fn u64t() -> Type {
    Type::Integer(IntegerType::U64)
}
fn block(value: Expr) -> Block {
    BlockBuilder::new(o("block")).yield_(value)
}
fn st(node: StatementNode<Expr, Block>) -> Statement {
    Statement {
        origin: o("statement"),
        node,
    }
}
fn op(operation: Primitive, a: Expr, b: Expr) -> Expr {
    e(ExprNode::Primitive {
        operation,
        operands: vec![a, b],
    })
}
fn eq(a: Expr, b: Expr) -> Expr {
    op(Primitive::Equal, a, b)
}
fn and(a: Expr, b: Expr) -> Expr {
    e(ExprNode::ShortCircuit {
        operation: LazyBoolean::And,
        left: a,
        right: b,
    })
}
fn or(a: Expr, b: Expr) -> Expr {
    e(ExprNode::ShortCircuit {
        operation: LazyBoolean::Or,
        left: a,
        right: b,
    })
}
fn between(v: Expr, lo: u64, hi: u64) -> Expr {
    and(
        op(Primitive::GreaterEqual, v.clone(), n(lo)),
        op(Primitive::LessEqual, v, n(hi)),
    )
}
fn choose(c: Expr, yes: Expr, no: Expr) -> Expr {
    e(ExprNode::If {
        condition: c,
        then_block: block(yes),
        else_block: block(no),
    })
}
fn field(value: Expr, name: &Symbol) -> Expr {
    e(ExprNode::Field {
        value,
        field: name.id.clone(),
    })
}
fn rec(ty: Type, fields: Vec<(&Symbol, Expr)>) -> Expr {
    e(ExprNode::Record {
        ty,
        fields: fields.into_iter().map(|(s, e)| (s.id.clone(), e)).collect(),
    })
}
fn call(f: &Symbol, types: Vec<Type>, args: Vec<Expr>) -> Expr {
    e(ExprNode::Call {
        function: f.id.clone(),
        type_arguments: types,
        receiver: None,
        arguments: args.into_iter().map(Argument::Value).collect(),
    })
}
fn ok(v: Expr) -> Expr {
    e(ExprNode::Ok {
        value: v,
        failure: Type::String,
    })
}
fn err(code: &str, success: Type) -> Expr {
    e(ExprNode::Err {
        value: text(code),
        success,
    })
}
fn guard(f: &Symbol, c: Expr, code: &str, success: Type) -> Statement {
    st(StatementNode::Eval(e(ExprNode::If {
        condition: c,
        then_block: BlockBuilder::new(o(code))
            .return_(f.id.clone(), err(code, success))
            .finish(),
        else_block: BlockBuilder::new(o("valid")).finish(),
    })))
}
fn branch(c: Expr, yes: Block, no: Block) -> Statement {
    st(StatementNode::Eval(e(ExprNode::If {
        condition: c,
        then_block: yes,
        else_block: no,
    })))
}
fn parameter(s: &Symbol, ty: Type) -> Parameter {
    Parameter {
        symbol: s.clone(),
        ty,
        mode: ParameterMode::Value,
    }
}
fn fun(s: &Symbol, ps: Vec<Parameter>, result: Type, body: Block) -> Function {
    FunctionBuilder::new(
        s.clone(),
        Signature {
            receiver: None,
            parameters: ps,
            result,
            effects: Effects {
                may_trap: true,
                ..Effects::default()
            },
        },
        Implementation::Body(body),
    )
    .finish()
}
fn record_type(s: &Symbol, params: Vec<Symbol>, fields: Vec<(&Symbol, Type)>) -> TypeDeclaration {
    TypeDeclaration {
        symbol: s.clone(),
        parameters: params,
        generic_contract: Default::default(),
        body: TypeBody::Record(
            fields
                .into_iter()
                .map(|(s, t)| Field {
                    symbol: s.clone(),
                    ty: t,
                })
                .collect(),
        ),
    }
}
fn byte(input: &Symbol, index: Expr) -> Expr {
    e(ExprNode::IntegerConvert {
        value: e(ExprNode::BufferRead {
            value: input.read(),
            index,
        }),
        to: IntegerType::U64,
    })
}
fn add(s: &Symbol, v: Expr) -> Statement {
    st(StatementNode::Assign {
        place: s.place(),
        value: op(Primitive::CheckedAdd, s.read(), v),
    })
}
fn unwrap_or_return(f: &Symbol, value: Expr, result: Type, s: &mut Symbols) -> Expr {
    let yes = sym(s, "success");
    let no = sym(s, "failure");
    e(ExprNode::Match {
        value,
        arms: vec![
            Arm {
                pattern: Pattern::Ok,
                binding: Some(yes.clone()),
                body: block(yes.read()),
            },
            Arm {
                pattern: Pattern::Err,
                binding: Some(no.clone()),
                body: BlockBuilder::new(o("propagate error"))
                    .return_(
                        f.id.clone(),
                        e(ExprNode::Err {
                            value: no.read(),
                            success: result,
                        }),
                    )
                    .finish(),
            },
        ],
    })
}

/// Build the target-neutral module. Import it and instantiate token generics in
/// the consumer's semantic program before checking/lowering.
pub fn library() -> Library {
    recipe(ModuleKey::new("sdf.provenance", "0.1.0"))
}

fn recipe(module: ModuleKey) -> Library {
    let mut s = Symbols::new(module.clone());
    let mut l = Library {
        draft: ProgramBuilder::new(module).finish(),
        position: sym(&mut s, "Position"),
        position_offset: sym(&mut s, "offset"),
        position_line: sym(&mut s, "line"),
        position_column: sym(&mut s, "column"),
        text_range: sym(&mut s, "TextRange"),
        text_start: sym(&mut s, "start"),
        text_end: sym(&mut s, "end"),
        location: sym(&mut s, "Location"),
        location_source: sym(&mut s, "source"),
        location_start: sym(&mut s, "start"),
        location_end: sym(&mut s, "end"),
        location_text: sym(&mut s, "text"),
        location_bytes: sym(&mut s, "bytes"),
        token: sym(&mut s, "Token"),
        token_value: sym(&mut s, "value"),
        token_origins: sym(&mut s, "origins"),
        binary_location: sym(&mut s, "binary_location"),
        text_location: sym(&mut s, "text_location"),
        text_position: sym(&mut s, "text_position"),
        detach_location: sym(&mut s, "detach_location"),
        make_token: sym(&mut s, "make_token"),
        derive_token: sym(&mut s, "derive_token"),
    };
    let t = sym(&mut s, "T");
    l.draft.types = vec![
        record_type(
            &l.position,
            vec![],
            vec![
                (&l.position_offset, u64t()),
                (&l.position_line, u64t()),
                (&l.position_column, u64t()),
            ],
        ),
        record_type(
            &l.text_range,
            vec![],
            vec![
                (&l.text_start, l.position_type()),
                (&l.text_end, l.position_type()),
            ],
        ),
        record_type(
            &l.location,
            vec![],
            vec![
                (&l.location_source, Type::String),
                (&l.location_start, u64t()),
                (&l.location_end, u64t()),
                (&l.location_text, Type::option(l.text_range_type())),
                (&l.location_bytes, Type::RetainedBytes),
            ],
        ),
        record_type(
            &l.token,
            vec![t.clone()],
            vec![
                (&l.token_value, Type::Parameter(t.id)),
                (&l.token_origins, Type::sequence(l.location_type())),
            ],
        ),
    ];
    l.draft.functions = vec![
        binary(&l, &mut s),
        position(&l, &mut s),
        text_location(&l, &mut s),
        detach(&l, &mut s),
        make_token(&l, &mut s),
        derive_token(&l, &mut s),
    ];
    l.draft.exports = l
        .draft
        .types
        .iter()
        .map(|d| d.symbol.id.clone())
        .chain(l.draft.functions.iter().map(|f| f.symbol.id.clone()))
        .collect();
    l
}
fn binary(l: &Library, s: &mut Symbols) -> Function {
    let f = &l.binary_location;
    let source = sym(s, "source");
    let input = sym(s, "input");
    let start = sym(s, "start");
    let end = sym(s, "end");
    let body = BlockBuilder::new(o("binary location"))
        .statement(guard(
            f,
            eq(source.read(), text("")),
            "invalid-source-id",
            l.location_type(),
        ))
        .statement(guard(
            f,
            or(
                op(Primitive::Greater, start.read(), end.read()),
                op(
                    Primitive::Greater,
                    end.read(),
                    e(ExprNode::BufferLength(input.read())),
                ),
            ),
            "invalid-range",
            l.location_type(),
        ))
        .yield_(ok(rec(
            l.location_type(),
            vec![
                (&l.location_source, source.read()),
                (&l.location_start, start.read()),
                (&l.location_end, end.read()),
                (&l.location_text, e(ExprNode::None(l.text_range_type()))),
                (
                    &l.location_bytes,
                    e(ExprNode::RetainedSlice {
                        value: input.read(),
                        offset: start.read(),
                        length: op(Primitive::CheckedSubtract, end.read(), start.read()),
                    }),
                ),
            ],
        )));
    fun(
        f,
        vec![
            parameter(&source, Type::String),
            parameter(&input, Type::RetainedBytes),
            parameter(&start, u64t()),
            parameter(&end, u64t()),
        ],
        Type::outcome(l.location_type(), Type::String),
        body,
    )
}
fn position(l: &Library, s: &mut Symbols) -> Function {
    let f = &l.text_position;
    let input = sym(s, "input");
    let offset = sym(s, "offset");
    let length = sym(s, "length");
    let i = sym(s, "index");
    let line = sym(s, "line");
    let column = sym(s, "column");
    let found = sym(s, "found");
    let scan = sym(s, "scan");
    let b = sym(s, "byte");
    let width = sym(s, "width");
    let j = sym(s, "continuation");
    let c = sym(s, "byte");
    let inner = sym(s, "continuations");
    let yes = sym(s, "position");
    let pos = || {
        rec(
            l.position_type(),
            vec![
                (&l.position_offset, offset.read()),
                (&l.position_line, line.read()),
                (&l.position_column, column.read()),
            ],
        )
    };
    let capture = || {
        branch(
            eq(i.read(), offset.read()),
            BlockBuilder::new(o("capture position"))
                .assign(found.place(), e(ExprNode::Some(pos())))
                .finish(),
            BlockBuilder::new(o("other offset")).finish(),
        )
    };
    let invalid_width = e(ExprNode::Block(
        BlockBuilder::new(o("invalid UTF-8 head"))
            .return_(f.id.clone(), err("invalid-utf8", l.position_type()))
            .finish(),
    ));
    let width_value = choose(
        op(Primitive::Less, b.read(), n(128)),
        n(1),
        choose(
            between(b.read(), 0xc2, 0xdf),
            n(2),
            choose(
                between(b.read(), 0xe0, 0xef),
                n(3),
                choose(between(b.read(), 0xf0, 0xf4), n(4), invalid_width),
            ),
        ),
    );
    let invalid_cont = or(
        op(Primitive::Less, c.read(), n(128)),
        op(Primitive::Greater, c.read(), n(191)),
    );
    let invalid_first = and(
        eq(j.read(), n(1)),
        or(
            or(
                and(
                    eq(b.read(), n(0xe0)),
                    op(Primitive::Less, c.read(), n(0xa0)),
                ),
                and(
                    eq(b.read(), n(0xed)),
                    op(Primitive::Greater, c.read(), n(0x9f)),
                ),
            ),
            or(
                and(
                    eq(b.read(), n(0xf0)),
                    op(Primitive::Less, c.read(), n(0x90)),
                ),
                and(
                    eq(b.read(), n(0xf4)),
                    op(Primitive::Greater, c.read(), n(0x8f)),
                ),
            ),
        ),
    );
    let crlf = and(
        eq(b.read(), n(13)),
        and(
            op(
                Primitive::Less,
                op(Primitive::CheckedAdd, i.read(), n(1)),
                length.read(),
            ),
            eq(
                byte(&input, op(Primitive::CheckedAdd, i.read(), n(1))),
                n(10),
            ),
        ),
    );
    let body = BlockBuilder::new(o("scan codepoint"))
        .statement(capture())
        .bind(b.clone(), byte(&input, i.read()))
        .bind(width.clone(), width_value)
        .statement(guard(
            f,
            op(
                Primitive::Greater,
                width.read(),
                op(Primitive::CheckedSubtract, length.read(), i.read()),
            ),
            "invalid-utf8",
            l.position_type(),
        ))
        .statement(st(StatementNode::CountedLoop {
            label: inner,
            counter: j.clone(),
            initial: n(1),
            condition: op(Primitive::Less, j.read(), width.read()),
            step: CountedStep::Increment(1),
            body: BlockBuilder::new(o("validate continuation"))
                .bind(
                    c.clone(),
                    byte(&input, op(Primitive::CheckedAdd, i.read(), j.read())),
                )
                .statement(guard(
                    f,
                    or(invalid_cont, invalid_first),
                    "invalid-utf8",
                    l.position_type(),
                ))
                .finish(),
        }))
        .statement(branch(
            crlf,
            BlockBuilder::new(o("CRLF"))
                .statement(guard(
                    f,
                    eq(offset.read(), op(Primitive::CheckedAdd, i.read(), n(1))),
                    "crlf-interior",
                    l.position_type(),
                ))
                .statement(add(&i, n(2)))
                .statement(add(&line, n(1)))
                .assign(column.place(), n(1))
                .finish(),
            BlockBuilder::new(o("scalar or LF"))
                .statement(add(&i, width.read()))
                .statement(branch(
                    eq(b.read(), n(10)),
                    BlockBuilder::new(o("LF"))
                        .statement(add(&line, n(1)))
                        .assign(column.place(), n(1))
                        .finish(),
                    BlockBuilder::new(o("scalar"))
                        .statement(add(&column, n(1)))
                        .finish(),
                ))
                .finish(),
        ))
        .finish();
    let body = BlockBuilder::new(o("text position"))
        .bind(length.clone(), e(ExprNode::BufferLength(input.read())))
        .statement(guard(
            f,
            op(Primitive::Greater, offset.read(), length.read()),
            "invalid-range",
            l.position_type(),
        ))
        .variable(i.clone(), n(0))
        .variable(line.clone(), n(1))
        .variable(column.clone(), n(1))
        .variable(found.clone(), e(ExprNode::None(l.position_type())))
        .statement(st(StatementNode::While {
            label: scan,
            condition: op(Primitive::Less, i.read(), length.read()),
            body,
        }))
        .statement(capture())
        .yield_(e(ExprNode::Match {
            value: found.read(),
            arms: vec![
                Arm {
                    pattern: Pattern::Some,
                    binding: Some(yes.clone()),
                    body: block(ok(yes.read())),
                },
                Arm {
                    pattern: Pattern::None,
                    binding: None,
                    body: block(err("utf8-boundary", l.position_type())),
                },
            ],
        }));
    fun(
        f,
        vec![
            parameter(&input, Type::RetainedBytes),
            parameter(&offset, u64t()),
        ],
        Type::outcome(l.position_type(), Type::String),
        body,
    )
}
fn text_location(l: &Library, s: &mut Symbols) -> Function {
    let f = &l.text_location;
    let source = sym(s, "source");
    let input = sym(s, "input");
    let start = sym(s, "start");
    let end = sym(s, "end");
    let base = sym(s, "location");
    let first = sym(s, "first");
    let last = sym(s, "last");
    let body = BlockBuilder::new(o("text location"))
        .bind(
            base.clone(),
            unwrap_or_return(
                f,
                call(
                    &l.binary_location,
                    vec![],
                    vec![source.read(), input.read(), start.read(), end.read()],
                ),
                l.location_type(),
                s,
            ),
        )
        .bind(
            first.clone(),
            unwrap_or_return(
                f,
                call(&l.text_position, vec![], vec![input.read(), start.read()]),
                l.location_type(),
                s,
            ),
        )
        .bind(
            last.clone(),
            unwrap_or_return(
                f,
                call(&l.text_position, vec![], vec![input.read(), end.read()]),
                l.location_type(),
                s,
            ),
        )
        .yield_(ok(rec(
            l.location_type(),
            vec![
                (&l.location_source, field(base.read(), &l.location_source)),
                (&l.location_start, start.read()),
                (&l.location_end, end.read()),
                (
                    &l.location_text,
                    e(ExprNode::Some(rec(
                        l.text_range_type(),
                        vec![(&l.text_start, first.read()), (&l.text_end, last.read())],
                    ))),
                ),
                (&l.location_bytes, field(base.read(), &l.location_bytes)),
            ],
        )));
    fun(
        f,
        vec![
            parameter(&source, Type::String),
            parameter(&input, Type::RetainedBytes),
            parameter(&start, u64t()),
            parameter(&end, u64t()),
        ],
        Type::outcome(l.location_type(), Type::String),
        body,
    )
}
fn detach(l: &Library, s: &mut Symbols) -> Function {
    let v = sym(s, "location");
    fun(
        &l.detach_location,
        vec![parameter(&v, l.location_type())],
        l.location_type(),
        block(rec(
            l.location_type(),
            vec![
                (&l.location_source, field(v.read(), &l.location_source)),
                (&l.location_start, field(v.read(), &l.location_start)),
                (&l.location_end, field(v.read(), &l.location_end)),
                (&l.location_text, field(v.read(), &l.location_text)),
                (
                    &l.location_bytes,
                    e(ExprNode::Detach(field(v.read(), &l.location_bytes))),
                ),
            ],
        )),
    )
}
fn make_token(l: &Library, s: &mut Symbols) -> Function {
    let t = sym(s, "T");
    let value = sym(s, "value");
    let origins = sym(s, "origins");
    let ty = Type::Parameter(t.id.clone());
    let mut f = fun(
        &l.make_token,
        vec![
            parameter(&value, ty.clone()),
            parameter(&origins, Type::sequence(l.location_type())),
        ],
        l.token_type(ty.clone()),
        block(rec(
            l.token_type(ty),
            vec![
                (&l.token_value, value.read()),
                (&l.token_origins, origins.read()),
            ],
        )),
    );
    f.signature.effects = Effects::default();
    f.type_parameters = vec![t];
    f
}
fn derive_token(l: &Library, s: &mut Symbols) -> Function {
    let a = sym(s, "A");
    let b = sym(s, "B");
    let previous = sym(s, "previous");
    let value = sym(s, "value");
    let at = Type::Parameter(a.id.clone());
    let bt = Type::Parameter(b.id.clone());
    let mut f = fun(
        &l.derive_token,
        vec![
            parameter(&previous, l.token_type(at)),
            parameter(&value, bt.clone()),
        ],
        l.token_type(bt.clone()),
        block(rec(
            l.token_type(bt),
            vec![
                (&l.token_value, value.read()),
                (&l.token_origins, field(previous.read(), &l.token_origins)),
            ],
        )),
    );
    f.signature.effects = Effects::default();
    f.type_parameters = vec![a, b];
    f
}

/// Exact semantic identity of the independently packaged library.
pub fn library_key() -> libraries::LibraryKey {
    libraries::LibraryKey::new("sdf.provenance", "0.2.0")
}

/// Build a library with explicit public ownership for descriptor/artifact emission.
/// The original module-only `library()` remains available during migration.
pub fn packaged_library() -> libraries::LibraryDraft {
    use libraries::*;
    let key = library_key();
    let path = ModulePath::new(["core"]);
    let recipe = recipe(key.module_key(&path));
    let exports = [
        recipe.position,
        recipe.text_range,
        recipe.location,
        recipe.token,
        recipe.binary_location,
        recipe.text_location,
        recipe.text_position,
        recipe.detach_location,
        recipe.make_token,
        recipe.derive_token,
    ];
    let mut builder = LibraryBuilder::new(key).module(path, recipe.draft);
    for symbol in exports {
        builder = builder.export([symbol.label], symbol.id);
    }
    builder.finish()
}

/// Canonical symbol handles for the existing independently packaged core module.
pub fn packaged_symbols() -> Library {
    recipe(library_key().module_key(&libraries::ModulePath::new(["core"])))
}
