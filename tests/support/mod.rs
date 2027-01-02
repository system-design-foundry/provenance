#![allow(dead_code)]
use sdf_provenance::{builder::*, library, Library};
pub mod native;
pub fn o(s: &str) -> Origin {
    Origin::Synthetic(s.into())
}
pub fn e(n: ExprNode<Expr, Block>) -> Expr {
    Expr::new(o("fixture"), n)
}
pub fn n(v: u64) -> Expr {
    e(ExprNode::Literal(Literal::Unsigned {
        value: v.into(),
        width: IntegerWidth::W64,
    }))
}
pub fn text(s: &str) -> Expr {
    e(ExprNode::Literal(Literal::String(s.into())))
}
pub fn boolean(v: bool) -> Expr {
    e(ExprNode::Literal(Literal::Bool(v)))
}
pub fn bytes(v: &[u8]) -> Expr {
    e(ExprNode::RetainedBytes(
        v.iter()
            .map(|v| {
                e(ExprNode::Literal(Literal::Unsigned {
                    value: (*v).into(),
                    width: IntegerWidth::W8,
                }))
            })
            .collect(),
    ))
}
pub fn block(v: Expr) -> Block {
    BlockBuilder::new(o("fixture")).yield_(v)
}
pub fn field(v: Expr, s: &Symbol) -> Expr {
    e(ExprNode::Field {
        value: v,
        field: s.id.clone(),
    })
}
pub fn eq(a: Expr, b: Expr) -> Expr {
    e(ExprNode::Primitive {
        operation: Primitive::Equal,
        operands: vec![a, b],
    })
}
pub fn all(values: Vec<Expr>) -> Expr {
    values.into_iter().fold(boolean(true), |a, b| {
        e(ExprNode::ShortCircuit {
            operation: LazyBoolean::And,
            left: a,
            right: b,
        })
    })
}
pub fn call(f: &Symbol, types: Vec<Type>, values: Vec<Expr>) -> Expr {
    e(ExprNode::Call {
        function: f.id.clone(),
        type_arguments: types,
        receiver: None,
        arguments: values.into_iter().map(Argument::Value).collect(),
    })
}
pub struct Cases {
    pub library: Library,
    pub symbols: Symbols,
    pub draft: DraftProgram,
    pub functions: Vec<Symbol>,
}
impl Cases {
    pub fn new() -> Self {
        let m = ModuleKey::new("provenance.tests", "1");
        Self {
            library: library(),
            symbols: Symbols::new(m.clone()),
            draft: ProgramBuilder::new(m).finish(),
            functions: vec![],
        }
    }
    pub fn sym(&mut self, label: &str) -> Symbol {
        self.symbols.allocate(label, o(label))
    }
    pub fn add(&mut self, f: Symbol, body: Block) {
        self.draft.functions.push(
            FunctionBuilder::new(
                f.clone(),
                Signature {
                    receiver: None,
                    parameters: vec![],
                    result: Type::Bool,
                    effects: Effects {
                        may_trap: true,
                        ..Effects::default()
                    },
                },
                Implementation::Body(body),
            )
            .finish(),
        );
        self.functions.push(f);
    }
    pub fn finish(self) -> (TypeCheckedProgram, Vec<FunctionInstance>) {
        let linked = Linker::new(self.draft)
            .import(self.library.draft)
            .link()
            .unwrap();
        let ids = self
            .functions
            .iter()
            .map(|s| FunctionInstance::monomorphic(linked.remap(&s.id).unwrap().clone()))
            .collect();
        (linked.check().unwrap(), ids)
    }
    pub fn outcome(&mut self, value: Expr, expected: Result<Expr, &str>) -> Expr {
        let yes = self.sym("success");
        let no = self.sym("failure");
        let (a, b) = match expected {
            Ok(v) => (eq(yes.read(), v), boolean(false)),
            Err(code) => (boolean(false), eq(no.read(), text(code))),
        };
        e(ExprNode::Match {
            value,
            arms: vec![
                Arm {
                    pattern: Pattern::Ok,
                    binding: Some(yes),
                    body: block(a),
                },
                Arm {
                    pattern: Pattern::Err,
                    binding: Some(no),
                    body: block(b),
                },
            ],
        })
    }
    pub fn position(&mut self, data: &[u8], offset: u64, wanted: Result<(u64, u64), &str>) {
        let f = self.sym("position_case");
        let l = &self.library;
        let value = call(&l.text_position, vec![], vec![bytes(data), n(offset)]);
        let expected = wanted.map(|(line, column)| {
            e(ExprNode::Record {
                ty: l.position_type(),
                fields: vec![
                    (l.position_offset.id.clone(), n(offset)),
                    (l.position_line.id.clone(), n(line)),
                    (l.position_column.id.clone(), n(column)),
                ],
            })
        });
        let result = self.outcome(value, expected);
        self.add(f, block(result));
    }
    pub fn unwrap(&mut self, f: &Symbol, value: Expr) -> Expr {
        let yes = self.sym("success");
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
                    binding: None,
                    body: BlockBuilder::new(o("unexpected error"))
                        .return_(f.id.clone(), boolean(false))
                        .finish(),
                },
            ],
        })
    }
}
