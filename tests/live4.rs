#[path = "support/packages.rs"]
mod packages;
mod support;
use sdf_provenance::{
    builder::{artifacts::*, libraries::*, *},
    library_key, packaged_library,
};
use std::{fs, path::Path, process::Command};
use support::*;
fn key(name: &str) -> LibraryKey {
    LibraryKey::new(name, "1")
}
fn export(lib: &LibraryKey, name: &str) -> ExportId {
    ExportId::new(lib.clone(), [name])
}
fn native(kind: u8, name: &str) -> NativeLocation {
    match kind {
        0 => NativeLocation::Rust {
            crate_name: name.into(),
        },
        1 => NativeLocation::CSharp {
            assembly: name.into(),
            namespace: format!("Fixtures.{name}"),
        },
        2 => NativeLocation::TypeScript {
            package: format!("fixture-{name}"),
        },
        _ => NativeLocation::Go {
            module: format!("example.test/{name}"),
            package: name.into(),
        },
    }
}
fn runtime(kind: u8) -> RuntimeArtifact {
    RuntimeArtifact {
        id: "shared_runtime".into(),
        native: native(kind, "shared_runtime"),
        abi_version: RUNTIME_ABI_VERSION,
    }
}
fn request(kind: u8, name: &str, lib: LibraryKey) -> ArtifactRequest {
    ArtifactRequest {
        id: name.into(),
        libraries: vec![lib],
        native: native(kind, name),
        runtime: runtime(kind),
    }
}
fn write_files(dir: &Path, files: &[GeneratedFile]) {
    for f in files {
        let p = dir.join(&f.path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, &f.contents).unwrap();
    }
}
fn save(dir: &Path, out: ArtifactOutput) {
    write_files(dir, &out.files);
    fs::write(dir.join("artifact.json"), out.manifest.to_json().unwrap()).unwrap();
}
fn load(root: &Path, name: &str) -> ArtifactManifest {
    ArtifactManifest::from_json(&fs::read(root.join(name).join("artifact.json")).unwrap()).unwrap()
}
fn admit(manifests: &[ArtifactManifest], roots: Vec<LibraryKey>) -> AdmittedInterfaces {
    manifests
        .iter()
        .flat_map(|m| m.interfaces.iter().cloned())
        .fold(DescriptorSet::new(), DescriptorSet::insert)
        .admit(roots)
        .unwrap()
}
fn invoke(
    h: &AdmittedInterfaces,
    k: &LibraryKey,
    name: &str,
    types: Vec<Type>,
    args: Vec<Expr>,
) -> Expr {
    e(ExprNode::Call {
        function: h.resolve(&export(k, name)).unwrap(),
        type_arguments: types,
        receiver: None,
        arguments: args.into_iter().map(Argument::Value).collect(),
    })
}
fn member(h: &AdmittedInterfaces, k: &LibraryKey, ty: &str, name: &str, value: Expr) -> Expr {
    e(ExprNode::Field {
        value,
        field: h.resolve_member(&export(k, ty), name).unwrap(),
    })
}
fn ty(h: &AdmittedInterfaces, k: &LibraryKey, name: &str) -> Type {
    Type::Named(h.resolve(&export(k, name)).unwrap())
}
fn signature(params: Vec<Parameter>, result: Type) -> Signature {
    Signature {
        receiver: None,
        parameters: params,
        result,
        effects: Effects {
            may_trap: true,
            ..Effects::default()
        },
    }
}
fn fun(symbol: Symbol, params: Vec<Parameter>, result: Type, body: Block) -> Function {
    FunctionBuilder::new(
        symbol,
        signature(params, result),
        Implementation::Body(body),
    )
    .finish()
}
fn param(symbol: Symbol, ty: Type) -> Parameter {
    Parameter {
        symbol,
        ty,
        mode: ParameterMode::Value,
    }
}
fn symbol(s: &mut Symbols, name: &str) -> Symbol {
    s.allocate(name, o(name))
}
fn statement(node: StatementNode<Expr, Block>) -> Statement {
    Statement {
        origin: o("package proof"),
        node,
    }
}
fn producer(kind: u8, root: &Path) {
    let lib = packaged_library();
    let checked = Linker::new_library(lib).link().unwrap().check().unwrap();
    let templates = sdf_provenance::template_package().unwrap();
    save(
        &root.join("provider"),
        ArtifactPlanner::new(request(kind, "provider", library_key()))
            .plan(&checked)
            .unwrap()
            .lower()
            .unwrap(),
    );
    fs::write(
        root.join("provider/templates.json"),
        templates.to_json().unwrap(),
    )
    .unwrap();
    write_files(&root.join("shared_runtime"), &runtime(kind).emit().unwrap());
}
fn templates(root: &Path) -> templates::TemplatePackage {
    templates::TemplatePackage::from_json(&fs::read(root.join("provider/templates.json")).unwrap())
        .unwrap()
}
fn diagnostics(kind: u8, root: &Path) {
    let provider = load(root, "provider");
    let h = admit(std::slice::from_ref(&provider), vec![library_key()])
        .with_templates(&templates(root))
        .unwrap();
    let pk = library_key();
    let dk = key("diagnostics");
    let path = ModulePath::root();
    let m = dk.module_key(&path);
    let mut s = Symbols::new(m.clone());
    let diag = symbol(&mut s, "Diagnostic");
    let payload = symbol(&mut s, "DiagnosticPayload");
    let code = symbol(&mut s, "code");
    let payload_type = Type::Named(payload.id.clone());
    let token = symbol(&mut s, "token");
    let message = symbol(&mut s, "message");
    let report = symbol(&mut s, "report");
    let sample = symbol(&mut s, "sample");
    let resource = symbol(&mut s, "Session");
    let release = symbol(&mut s, "release");
    let acquire = symbol(&mut s, "acquire");
    let count = symbol(&mut s, "count");
    let shares = symbol(&mut s, "shares");
    let trace = symbol(&mut s, "trace");
    let foreign_trap = symbol(&mut s, "foreign_trap");
    let report_owner = symbol(&mut s, "report owner");
    let trap_owner = symbol(&mut s, "trap owner");
    let source = symbol(&mut s, "source");
    let input = symbol(&mut s, "input");
    let start = symbol(&mut s, "start");
    let end = symbol(&mut s, "end");
    let value = symbol(&mut s, "value");
    let loc = symbol(&mut s, "location");
    let err = symbol(&mut s, "error");
    let u = Type::Integer(IntegerType::U64);
    let location = ty(&h, &pk, "Location");
    let token_type = Type::Apply {
        template: h.resolve(&export(&pk, "Token")).unwrap(),
        arguments: vec![payload_type.clone()],
    };
    let dt = Type::Named(diag.id.clone());
    let outcome = Type::Outcome {
        success: Box::new(dt.clone()),
        failure: Box::new(Type::String),
    };
    let report_body = e(ExprNode::Match {
        value: invoke(
            &h,
            &pk,
            "text_location",
            vec![],
            vec![source.read(), input.read(), start.read(), end.read()],
        ),
        arms: vec![
            Arm {
                pattern: Pattern::Ok,
                binding: Some(loc.clone()),
                body: block(e(ExprNode::Ok {
                    value: e(ExprNode::Record {
                        ty: dt.clone(),
                        fields: vec![
                            (message.id.clone(), text("unexpected token")),
                            (
                                token.id.clone(),
                                invoke(
                                    &h,
                                    &pk,
                                    "make_token",
                                    vec![payload_type.clone()],
                                    vec![
                                        e(ExprNode::Record {
                                            ty: payload_type,
                                            fields: vec![(code.id.clone(), value.read())],
                                        }),
                                        e(ExprNode::Sequence {
                                            item: location,
                                            values: vec![loc.read()],
                                        }),
                                    ],
                                ),
                            ),
                        ],
                    }),
                    failure: Type::String,
                })),
            },
            Arm {
                pattern: Pattern::Err,
                binding: Some(err.clone()),
                body: block(e(ExprNode::Err {
                    value: err.read(),
                    success: dt.clone(),
                })),
            },
        ],
    });
    let raw = symbol(&mut s, "owner");
    let a = symbol(&mut s, "a");
    let b = symbol(&mut s, "b");
    let rt = Type::Named(resource.id.clone());
    let contract = ContractKey {
        name: "live4.session".into(),
        version: 1,
    };
    let external = |sym: Symbol, params, result, name: &str| {
        let mut sig = signature(params, result);
        sig.effects = Effects::default();
        FunctionBuilder::new(
            sym,
            sig,
            Implementation::External(ContractKey {
                name: name.into(),
                version: 1,
            }),
        )
        .finish()
    };
    let p = ProgramBuilder::new(m)
        .declaration(TypeDeclaration {
            symbol: payload.clone(),
            parameters: vec![],
            generic_contract: Default::default(),
            body: TypeBody::Record(vec![Field {
                symbol: code,
                ty: u.clone(),
            }]),
        })
        .declaration(TypeDeclaration {
            symbol: diag.clone(),
            parameters: vec![],
            generic_contract: Default::default(),
            body: TypeBody::Record(vec![
                Field {
                    symbol: message,
                    ty: Type::String,
                },
                Field {
                    symbol: token,
                    ty: token_type,
                },
            ]),
        })
        .declaration(TypeDeclaration {
            symbol: resource.clone(),
            parameters: vec![],
            generic_contract: Default::default(),
            body: TypeBody::Resource {
                contract: contract.clone(),
                release: release.id.clone(),
            },
        })
        .function(fun(
            report.clone(),
            vec![
                param(source, Type::String),
                param(input, Type::RetainedBytes),
                param(start, u.clone()),
                param(end, u.clone()),
                param(value, u.clone()),
            ],
            outcome.clone(),
            BlockBuilder::new(o("foreign report scope"))
                .statement(statement(StatementNode::Using {
                    binding: report_owner,
                    acquire: call(&acquire, vec![], vec![]),
                    body: BlockBuilder::new(o("foreign return"))
                        .return_(report.id.clone(), report_body)
                        .finish(),
                }))
                .finish(),
        ))
        .function(fun(
            sample.clone(),
            vec![],
            outcome,
            block(call(
                &report,
                vec![],
                vec![
                    text("source@1"),
                    bytes("α\r\n🙂z".as_bytes()),
                    n(4),
                    n(8),
                    n(42),
                ],
            )),
        ))
        .function(external(
            release.clone(),
            vec![Parameter {
                symbol: raw,
                ty: Type::Owned(Box::new(rt.clone())),
                mode: ParameterMode::Consume,
            }],
            Type::Unit,
            "HostRelease",
        ))
        .function(external(
            acquire.clone(),
            vec![],
            Type::Owned(Box::new(rt)),
            "HostAcquire",
        ))
        .function(fun(
            foreign_trap.clone(),
            vec![],
            Type::Unit,
            BlockBuilder::new(o("foreign trap scope"))
                .statement(statement(StatementNode::Using {
                    binding: trap_owner,
                    acquire: call(&acquire, vec![], vec![]),
                    body: BlockBuilder::new(o("foreign divide"))
                        .eval(e(ExprNode::Primitive {
                            operation: Primitive::CheckedDivide,
                            operands: vec![n(1), n(0)],
                        }))
                        .finish(),
                }))
                .finish(),
        ))
        .function(external(trace.clone(), vec![], Type::String, "HostTrace"))
        .function(external(count.clone(), vec![], u, "HostCount"))
        .function(external(
            shares.clone(),
            vec![param(a, Type::RetainedBytes), param(b, Type::RetainedBytes)],
            Type::Bool,
            "HostShares",
        ))
        .finish();
    let mut lib = LibraryBuilder::new(dk.clone())
        .dependency(pk)
        .module(path, p);
    for sym in [
        diag,
        payload,
        resource,
        report,
        sample,
        release,
        acquire,
        count,
        shares,
        trace,
        foreign_trap,
    ] {
        lib = lib.export([sym.label.clone()], sym.id);
    }
    let checked = Linker::new_library(lib.finish())
        .import_interfaces(&h)
        .link()
        .unwrap()
        .check()
        .unwrap();
    let planner =
        ArtifactPlanner::new(request(kind, "diagnostics", dk.clone())).reference(provider);
    let r = checked
        .library_context()
        .resolve(&export(&dk, "Session"))
        .unwrap();
    let planner = if kind == 0 {
        planner.rust_providers(
            capability::RustProfile::default(),
            checked
                .instances()
                .filter_map(|(i, f)| {
                    if let Implementation::External(c) = &f.implementation {
                        if c.name.starts_with("Host") {
                            Some((
                                i.clone(),
                                capability::RustBinding::for_function(f, &c.name).unwrap(),
                            ))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                })
                .collect(),
            [(
                Type::Named(r.clone()),
                capability::RustResourceBinding {
                    contract: contract.clone(),
                    type_path: "u64".into(),
                },
            )]
            .into(),
        )
    } else {
        planner.portable_providers(
            portable::Profile::new(match kind {
                1 => portable::Target::CSharp,
                2 => portable::Target::TypeScript,
                _ => portable::Target::Go,
            }),
            checked
                .instances()
                .filter_map(|(i, f)| {
                    if let Implementation::External(c) = &f.implementation {
                        if c.name.starts_with("Host") {
                            Some((
                                i.clone(),
                                portable::Binding::for_function(f, &c.name).unwrap(),
                            ))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                })
                .collect(),
            [(
                Type::Named(r.clone()),
                portable::ResourceBinding { contract },
            )]
            .into(),
        )
    };
    let mut output = planner.plan(&checked).unwrap().lower().unwrap();
    let host=match kind {
      0=>"static RELEASES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);static TRACE:std::sync::Mutex<String>=std::sync::Mutex::new(String::new());fn HostRelease(id:u64){RELEASES.fetch_add(1,std::sync::atomic::Ordering::SeqCst);TRACE.lock().unwrap().push_str(&format!(\"{id},\"));}fn HostAcquire()->SdfOwner<u64>{SdfOwner::new(NEXT.fetch_add(1,std::sync::atomic::Ordering::SeqCst)+1,HostRelease)}fn HostTrace()->String{TRACE.lock().unwrap().clone()}fn HostCount()->u64{RELEASES.load(std::sync::atomic::Ordering::SeqCst)}fn HostShares(a:SdfBytes,b:SdfBytes)->bool{a.shares_backing(&b)}",
      1=>"public static partial class SdfProgram {static ulong Releases, Next;static string Trace=\"\";static SdfValue HostRelease(SdfValue v){Releases++;Trace += (ulong)SdfRaw(v)+\",\";return SdfUnit();}static SdfValue HostAcquire(){return SdfOwn(++Next,HostRelease);}static SdfValue HostTrace(){return SdfText(Trace);}static SdfValue HostCount(){return SdfN(Releases.ToString(),64,false);}static SdfValue HostShares(SdfValue a,SdfValue b){return SdfBool(SdfShares(a,b));}}",
      2=>"let releases=0,next=0,trace=\"\";function HostRelease(v:SdfValue):SdfValue{releases++;trace+=String(SdfRaw(v))+\",\";return SdfUnit();}function HostAcquire():SdfValue{return SdfOwn(++next,HostRelease);}function HostTrace():SdfValue{return SdfText(trace);}function HostCount():SdfValue{return SdfN(String(releases),64,false);}function HostShares(a:SdfValue,b:SdfValue):SdfValue{return SdfBool(SdfShares(a,b));}",
      _=>"package diagnostics\nimport (\"fmt\";. \"example.test/shared_runtime\")\nvar releases,next uint64\nvar trace string\nfunc HostRelease(v *SdfValue)*SdfValue{releases++;trace+=fmt.Sprint(SdfRaw(v))+\",\";return SdfUnit()}\nfunc HostAcquire()*SdfValue{next++;return SdfOwn(next,HostRelease)}\nfunc HostTrace()*SdfValue{return SdfText(trace)}\nfunc HostCount()*SdfValue{return SdfN(fmt.Sprint(releases),64,false)}\nfunc HostShares(a,b *SdfValue)*SdfValue{return SdfBool(SdfShares(a,b))}\n",
    };
    if kind == 3 {
        output.files.push(GeneratedFile {
            path: "hosts.go".into(),
            contents: host.into(),
        });
    } else {
        output.files[0].contents.push_str(host);
    }
    save(&root.join("diagnostics"), output);
}
// No templates are admitted here: diagnostics owns the concrete Token layout.
fn reader(kind: u8, root: &Path) {
    assert!(!root.join("provider/templates.json").exists());
    let provider = load(root, "provider");
    let diagnostics = load(root, "diagnostics");
    let pk = library_key();
    let dk = key("diagnostics");
    let rk = key("reader");
    let h = admit(&[provider.clone(), diagnostics.clone()], vec![dk.clone()]);
    let path = ModulePath::root();
    let m = rk.module_key(&path);
    let mut s = Symbols::new(m.clone());
    let inspect = symbol(&mut s, "inspect");
    let diagnostic = symbol(&mut s, "diagnostic");
    let token = member(&h, &dk, "Diagnostic", "token", diagnostic.read());
    let payload = member(&h, &pk, "Token", "value", token.clone());
    let origins = member(&h, &pk, "Token", "origins", token);
    let location = e(ExprNode::SequenceIndex {
        value: origins,
        index: n(0),
        policy: IndexPolicy::Checked,
    });
    let body = all(vec![
        eq(member(&h, &dk, "DiagnosticPayload", "code", payload), n(42)),
        eq(
            member(&h, &pk, "Location", "bytes", location),
            bytes("🙂".as_bytes()),
        ),
    ]);
    let program = ProgramBuilder::new(m)
        .function(fun(
            inspect.clone(),
            vec![param(diagnostic, ty(&h, &dk, "Diagnostic"))],
            Type::Bool,
            block(body),
        ))
        .finish();
    let lib = LibraryBuilder::new(rk.clone())
        .dependency(dk)
        .dependency(pk)
        .module(path, program)
        .export(["inspect"], inspect.id)
        .finish();
    let checked = Linker::new_library(lib)
        .import_interfaces(&h)
        .link()
        .unwrap()
        .check()
        .unwrap();
    let output = ArtifactPlanner::new(request(kind, "reader", rk))
        .reference(provider)
        .reference(diagnostics)
        .plan(&checked)
        .unwrap()
        .lower()
        .unwrap();
    assert!(
        output.manifest.types.is_empty(),
        "reader must reuse existing native layouts"
    );
    save(&root.join("reader"), output);
}
fn consumer(kind: u8, root: &Path) {
    // This stage acquires contracts, native manifests and explicitly published templates.
    let provider = load(root, "provider");
    let diagnostics = load(root, "diagnostics");
    let pk = library_key();
    let dk = key("diagnostics");
    let ck = key("consumer");
    let reader = load(root, "reader");
    let rk = key("reader");
    let h = admit(
        &[provider.clone(), diagnostics.clone(), reader.clone()],
        vec![rk.clone()],
    )
    .with_templates(&templates(root))
    .unwrap();
    let path = ModulePath::root();
    let m = ck.module_key(&path);
    let mut s = Symbols::new(m.clone());
    let mut program = ProgramBuilder::new(m).finish();
    let mut exports = vec![];
    for label in ["run", "returned", "failure_path", "trap"] {
        let f = symbol(&mut s, label);
        let owner = symbol(&mut s, "session");
        let d = symbol(&mut s, "diagnostic");
        let error = symbol(&mut s, "error");
        let backing = symbol(&mut s, "input backing");
        let input = backing.read();
        let result = invoke(
            &h,
            &dk,
            "report",
            vec![],
            vec![
                text("source@1"),
                input.clone(),
                n(4),
                n(if label == "failure_path" { 99 } else { 8 }),
                n(42),
            ],
        );
        let payload_type = ty(&h, &dk, "DiagnosticPayload");
        let outcome = Type::Outcome {
            success: Box::new(Type::Bool),
            failure: Box::new(Type::String),
        };
        let answer = symbol(&mut s, "answer");
        let mut body = BlockBuilder::new(o(label));
        if label == "failure_path" {
            let failure = e(ExprNode::Match {
                value: result,
                arms: vec![
                    Arm {
                        pattern: Pattern::Ok,
                        binding: None,
                        body: block(e(ExprNode::Ok {
                            value: boolean(false),
                            failure: Type::String,
                        })),
                    },
                    Arm {
                        pattern: Pattern::Err,
                        binding: Some(error.clone()),
                        body: block(e(ExprNode::Err {
                            value: error.read(),
                            success: Type::Bool,
                        })),
                    },
                ],
            });
            body = body.return_(f.id.clone(), failure);
        } else if label == "trap" {
            body = body
                .eval(invoke(&h, &dk, "foreign_trap", vec![], vec![]))
                // Observable sentinel: this acquisition must never execute.
                .statement(statement(StatementNode::Using {
                    binding: symbol(&mut s, "unreachable owner"),
                    acquire: invoke(&h, &dk, "acquire", vec![], vec![]),
                    body: BlockBuilder::new(o("unreachable")).finish(),
                }));
        } else {
            let diagnostic = e(ExprNode::Match {
                value: result,
                arms: vec![
                    Arm {
                        pattern: Pattern::Ok,
                        binding: Some(d.clone()),
                        body: block(d.read()),
                    },
                    Arm {
                        pattern: Pattern::Err,
                        binding: None,
                        body: BlockBuilder::new(o("unexpected failure"))
                            .return_(f.id.clone(), boolean(false))
                            .finish(),
                    },
                ],
            });
            let local = symbol(&mut s, "retained diagnostic");
            body = body.bind(local.clone(), diagnostic);
            let token = member(&h, &dk, "Diagnostic", "token", local.read());
            let origins = member(&h, &pk, "Token", "origins", token.clone());
            let loc = e(ExprNode::SequenceIndex {
                value: origins.clone(),
                index: n(0),
                policy: IndexPolicy::Checked,
            });
            let detached = invoke(&h, &pk, "detach_location", vec![], vec![loc.clone()]);
            let visible = member(&h, &pk, "Location", "bytes", loc.clone());
            let detached_bytes = member(&h, &pk, "Location", "bytes", detached);
            let derived = invoke(
                &h,
                &pk,
                "derive_token",
                vec![payload_type, Type::String],
                vec![token.clone(), text("rewritten")],
            );
            let coordinates = symbol(&mut s, "coordinates");
            let start_position = member(&h, &pk, "TextRange", "start", coordinates.read());
            let end_position = member(&h, &pk, "TextRange", "end", coordinates.read());
            let coordinates_check = e(ExprNode::Match {
                value: member(&h, &pk, "Location", "text", loc.clone()),
                arms: vec![
                    Arm {
                        pattern: Pattern::Some,
                        binding: Some(coordinates),
                        body: block(all(vec![
                            eq(
                                member(&h, &pk, "Position", "offset", start_position.clone()),
                                n(4),
                            ),
                            eq(
                                member(&h, &pk, "Position", "line", start_position.clone()),
                                n(2),
                            ),
                            eq(member(&h, &pk, "Position", "column", start_position), n(1)),
                            eq(
                                member(&h, &pk, "Position", "offset", end_position.clone()),
                                n(8),
                            ),
                            eq(
                                member(&h, &pk, "Position", "line", end_position.clone()),
                                n(2),
                            ),
                            eq(member(&h, &pk, "Position", "column", end_position), n(2)),
                        ])),
                    },
                    Arm {
                        pattern: Pattern::None,
                        binding: None,
                        body: block(boolean(false)),
                    },
                ],
            });
            let checks = all(vec![
                coordinates_check,
                eq(
                    member(&h, &dk, "Diagnostic", "message", local.read()),
                    text("unexpected token"),
                ),
                eq(
                    member(
                        &h,
                        &dk,
                        "DiagnosticPayload",
                        "code",
                        member(&h, &pk, "Token", "value", token),
                    ),
                    n(42),
                ),
                eq(e(ExprNode::SequenceLength(origins.clone())), n(1)),
                eq(
                    member(&h, &pk, "Location", "source", loc.clone()),
                    text("source@1"),
                ),
                eq(member(&h, &pk, "Location", "start", loc.clone()), n(4)),
                eq(member(&h, &pk, "Location", "end", loc), n(8)),
                eq(visible.clone(), bytes("🙂".as_bytes())),
                eq(detached_bytes.clone(), visible.clone()),
                invoke(&h, &dk, "shares", vec![], vec![visible.clone(), input]),
                eq(
                    invoke(&h, &dk, "shares", vec![], vec![visible, detached_bytes]),
                    boolean(false),
                ),
                eq(
                    member(&h, &pk, "Token", "origins", derived.clone()),
                    origins,
                ),
                eq(
                    member(&h, &pk, "Token", "value", derived),
                    text("rewritten"),
                ),
            ]);
            if label == "returned" {
                body = body.return_(f.id.clone(), checks);
            } else {
                body = body.assign(answer.place(), checks);
            }
        }
        // run yields its test value through an outer local, after session cleanup.
        let using = statement(StatementNode::Using {
            binding: owner,
            acquire: invoke(&h, &dk, "acquire", vec![], vec![]),
            body: body.finish(),
        });
        let outer = BlockBuilder::new(o(label))
            .bind(backing, bytes("α\r\n🙂z".as_bytes()))
            .variable(answer.clone(), boolean(false))
            .statement(using);
        let outer = if label == "returned" || label == "failure_path" {
            outer.finish()
        } else {
            outer.yield_(answer.read())
        };
        program.functions.push(fun(
            f.clone(),
            vec![],
            if label == "failure_path" {
                outcome
            } else {
                Type::Bool
            },
            outer,
        ));
        exports.push(f);
    }
    // The sample's backing was created in diagnostics; no caller buffer keeps it alive.
    let lifetime = symbol(&mut s, "lifetime");
    let retained = symbol(&mut s, "retained");
    let retained_token = member(&h, &dk, "Diagnostic", "token", retained.read());
    let retained_origins = member(&h, &pk, "Token", "origins", retained_token);
    let retained_loc = e(ExprNode::SequenceIndex {
        value: retained_origins,
        index: n(0),
        policy: IndexPolicy::Checked,
    });
    let retained_bytes = member(&h, &pk, "Location", "bytes", retained_loc);
    program.functions.push(fun(
        lifetime.clone(),
        vec![],
        Type::Bool,
        block(e(ExprNode::Match {
            value: invoke(&h, &dk, "sample", vec![], vec![]),
            arms: vec![
                Arm {
                    pattern: Pattern::Ok,
                    binding: Some(retained.clone()),
                    body: block(all(vec![
                        eq(retained_bytes, bytes("🙂".as_bytes())),
                        invoke(&h, &rk, "inspect", vec![], vec![retained.read()]),
                    ])),
                },
                Arm {
                    pattern: Pattern::Err,
                    binding: None,
                    body: block(boolean(false)),
                },
            ],
        })),
    ));
    exports.push(lifetime);
    let failure = symbol(&mut s, "failure");
    let err = symbol(&mut s, "expected error");
    let failed = exports.iter().find(|f| f.label == "failure_path").unwrap();
    program.functions.push(fun(
        failure.clone(),
        vec![],
        Type::Bool,
        block(e(ExprNode::Match {
            value: call(failed, vec![], vec![]),
            arms: vec![
                Arm {
                    pattern: Pattern::Ok,
                    binding: None,
                    body: block(boolean(false)),
                },
                Arm {
                    pattern: Pattern::Err,
                    binding: Some(err.clone()),
                    body: block(eq(err.read(), text("invalid-range"))),
                },
            ],
        })),
    ));
    exports.push(failure);
    let mut lib = LibraryBuilder::new(ck.clone())
        .dependency(rk)
        .dependency(pk)
        .dependency(dk)
        .module(path, program);
    for f in exports {
        lib = lib.export([f.label.clone()], f.id);
    }
    let checked = Linker::new_library(lib.finish())
        .import_interfaces(&h)
        .link()
        .unwrap()
        .check()
        .unwrap();
    save(
        &root.join("consumer"),
        ArtifactPlanner::new(request(kind, "consumer", ck))
            .reference(provider)
            .reference(diagnostics)
            .reference(reader)
            .plan(&checked)
            .unwrap()
            .lower()
            .unwrap(),
    );
}
#[test]
#[ignore = "invoked in isolated subprocesses by the Live 4 proof"]
fn package_stage() {
    let root = std::env::var("SDF_LIVE4_ROOT").unwrap();
    let kind = std::env::var("SDF_LIVE4_TARGET").unwrap().parse().unwrap();
    let stage = std::env::var("SDF_LIVE4_STAGE").unwrap();
    match stage.as_str() {
        "provider" => producer(kind, Path::new(&root)),
        "diagnostics" => diagnostics(kind, Path::new(&root)),
        "reader" => reader(kind, Path::new(&root)),
        "consumer" => consumer(kind, Path::new(&root)),
        _ => panic!("unknown stage"),
    }
}
#[test]
fn actual_provenance_diagnostics_and_header_consumer_build_independently() {
    for kind in 0..4 {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target/live4")
            .join(format!(
                "{}-{kind}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        fs::create_dir_all(&root).unwrap();
        for stage in ["provider", "diagnostics", "reader", "consumer"] {
            let stage_root = root.join(format!("semantic-{stage}"));
            fs::create_dir_all(&stage_root).unwrap();
            for dependency in match stage {
                "provider" => vec![],
                "diagnostics" => vec!["provider"],
                "reader" => vec!["provider", "diagnostics"],
                _ => vec!["provider", "diagnostics", "reader"],
            } {
                let destination = stage_root.join(dependency);
                fs::create_dir_all(&destination).unwrap();
                fs::copy(
                    root.join(dependency).join("artifact.json"),
                    destination.join("artifact.json"),
                )
                .unwrap();
                if dependency == "provider" && stage != "reader" {
                    fs::copy(
                        root.join(dependency).join("templates.json"),
                        destination.join("templates.json"),
                    )
                    .unwrap();
                }
                assert_eq!(
                    fs::read_dir(&destination).unwrap().count(),
                    if dependency == "provider" && stage != "reader" {
                        2
                    } else {
                        1
                    }
                );
            }
            let out = Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "package_stage", "--nocapture"])
                .env("SDF_LIVE4_ROOT", &stage_root)
                .env("SDF_LIVE4_TARGET", kind.to_string())
                .env("SDF_LIVE4_STAGE", stage)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{stage}: {}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            fs::rename(stage_root.join(stage), root.join(stage)).unwrap();
            if stage == "provider" {
                fs::rename(
                    stage_root.join("shared_runtime"),
                    root.join("shared_runtime"),
                )
                .unwrap();
            }
        }
        let c = load(&root, "consumer");
        let d = load(&root, "diagnostics");
        assert_eq!(
            packages::compile_and_run(kind, &root, &c, &d),
            "true\n2\n2,1,\ntrue\n4\n2,1,4,3,\ntrue\n6\n2,1,4,3,6,5,\ntrue\n7\n2,1,4,3,6,5,7,\ntrap\n9\n2,1,4,3,6,5,7,9,8,\ntrue\n10\n2,1,4,3,6,5,7,9,8,10,\n"
        );
    }
}
