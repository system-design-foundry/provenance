//! A consumer imports provenance, attaches a parsed value to source, and emits it.
use sdf_provenance::{builder::*, library};
fn e(node: ExprNode<Expr, Block>) -> Expr {
    Expr::new(Origin::Synthetic("example".into()), node)
}
fn n(value: u64) -> Expr {
    e(ExprNode::Literal(Literal::Unsigned {
        value: value.into(),
        width: IntegerWidth::W64,
    }))
}
fn call(s: &Symbol, types: Vec<Type>, args: Vec<Expr>) -> Expr {
    e(ExprNode::Call {
        function: s.id.clone(),
        type_arguments: types,
        receiver: None,
        arguments: args.into_iter().map(Argument::Value).collect(),
    })
}
fn main() -> Result<(), Vec<Diagnostic>> {
    let l = library();
    let m = ModuleKey::new("provenance.example", "1");
    let mut symbols = Symbols::new(m.clone());
    let o = Origin::Synthetic("example".into());
    let f = symbols.allocate("answer", o.clone());
    let location = symbols.allocate("location", o.clone());
    let token = symbols.allocate("token", o.clone());
    let failure = symbols.allocate("failure", o.clone());
    let u64t = Type::Integer(IntegerType::U64);
    let input = e(ExprNode::RetainedBytes(
        b"answer = 42"
            .iter()
            .map(|b| {
                e(ExprNode::Literal(Literal::Unsigned {
                    value: (*b).into(),
                    width: IntegerWidth::W8,
                }))
            })
            .collect(),
    ));
    let located = call(
        &l.text_location,
        vec![],
        vec![
            e(ExprNode::Literal(Literal::String("example.src@1".into()))),
            input,
            n(9),
            n(11),
        ],
    );
    let origins = e(ExprNode::Sequence {
        item: l.location_type(),
        values: vec![location.read()],
    });
    let body = e(ExprNode::Match {
        value: located,
        arms: vec![
            Arm {
                pattern: Pattern::Ok,
                binding: Some(location),
                body: BlockBuilder::new(o.clone())
                    .bind(
                        token.clone(),
                        call(&l.make_token, vec![u64t.clone()], vec![n(42), origins]),
                    )
                    .yield_(e(ExprNode::Ok {
                        value: e(ExprNode::Field {
                            value: token.read(),
                            field: l.token_value.id,
                        }),
                        failure: Type::String,
                    })),
            },
            Arm {
                pattern: Pattern::Err,
                binding: Some(failure.clone()),
                body: BlockBuilder::new(o.clone()).yield_(e(ExprNode::Err {
                    value: failure.read(),
                    success: u64t.clone(),
                })),
            },
        ],
    });
    let root = ProgramBuilder::new(m)
        .function(
            FunctionBuilder::new(
                f.clone(),
                Signature {
                    receiver: None,
                    parameters: vec![],
                    result: Type::outcome(u64t, Type::String),
                    effects: Effects {
                        may_trap: true,
                        ..Effects::default()
                    },
                },
                Implementation::Body(BlockBuilder::new(o).yield_(body)),
            )
            .finish(),
        )
        .finish();
    let linked = Linker::new(root).import(l.draft).link()?;
    let id = FunctionInstance::monomorphic(linked.remap(&f.id).unwrap().clone());
    let checked = linked.check()?;
    let arg = std::env::args().nth(1).unwrap_or_else(|| "rust".into());
    if arg == "rust" {
        let plan = capability::plan_rust(
            &checked,
            &capability::RustProfile::default(),
            capability::RustBindings::new(),
        )?;
        let p = lowering::lower_rust(&plan)?;
        println!(
            "{}\nfn main(){{println!(\"{{:?}}\",{}());}}",
            rendering::render_rust(&p),
            p.function_name(&id).unwrap()
        );
    } else {
        use portable::*;
        let target = match arg.as_str() {
            "csharp" => Target::CSharp,
            "typescript" => Target::TypeScript,
            "go" => Target::Go,
            _ => {
                eprintln!("usage: emit [rust|csharp|typescript|go]");
                std::process::exit(2)
            }
        };
        let plan = plan(
            &checked,
            &Profile::new(target),
            Bindings::new(),
            Resources::new(),
        )?;
        let p = portable_lowering::lower(&plan)?;
        let name = p.function_name(&id).unwrap();
        print!("{}", rendering::render_portable(&p));
        match target{
   Target::CSharp=>println!("public static partial class SdfProgram{{public static void Main(){{Console.WriteLine(SdfObserve({name}));}}}}"),
   Target::TypeScript=>println!("console.log(SdfObserve({name}));"),
   Target::Go=>println!("func main(){{fmt.Println(SdfObserve({name}))}}"),
  }
    }
    Ok(())
}
