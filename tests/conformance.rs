mod support;
use sdf_provenance::builder::*;
use support::*;

#[test]
fn locations_unicode_and_token_derivation_execute_on_all_four_targets() {
    let mut c = Cases::new();
    // The oracle uses Rust's UTF-8 decoder, independently of the semantic scanner.
    for text_value in [
        "",
        "plain",
        "a\né",
        "α\r\n🙂z",
        "x\ry",
        "e\u{301}\t界",
        "\0\u{7f}\u{80}\u{7ff}\u{800}\u{ffff}\u{10000}\u{10ffff}",
    ] {
        let mut positions = std::collections::BTreeMap::new();
        let (mut line, mut col) = (1, 1);
        let mut chars = text_value.char_indices().peekable();
        positions.insert(0, (line, col));
        while let Some((index, ch)) = chars.next() {
            let end = if ch == '\r' && chars.peek().is_some_and(|(_, c)| *c == '\n') {
                let (j, _) = chars.next().unwrap();
                line += 1;
                col = 1;
                j + 1
            } else {
                if ch == '\n' {
                    line += 1;
                    col = 1
                } else {
                    col += 1
                }
                index + ch.len_utf8()
            };
            positions.insert(end, (line, col));
        }
        for offset in 0..=text_value.len() {
            let wanted = if offset > 0
                && text_value.as_bytes()[offset - 1] == b'\r'
                && text_value.as_bytes().get(offset) == Some(&b'\n')
            {
                Err("crlf-interior")
            } else {
                positions.get(&offset).copied().ok_or("utf8-boundary")
            };
            c.position(text_value.as_bytes(), offset as u64, wanted);
        }
        c.position(
            text_value.as_bytes(),
            text_value.len() as u64 + 1,
            Err("invalid-range"),
        );
    }
    for invalid in [
        &[0x80][..],
        &[0xc0, 0x80],
        &[0xc1, 0xbf],
        &[0xc2],
        &[0xe0, 0x9f, 0x80],
        &[0xed, 0xa0, 0x80],
        &[0xf0, 0x8f, 0xbf, 0xbf],
        &[0xf4, 0x90, 0x80, 0x80],
        &[0xf5, 0x80, 0x80, 0x80],
        &[0xff],
        &[b'a', 0xe2, 0x82],
        &[0xe2, b'x', 0xac],
    ] {
        assert!(std::str::from_utf8(invalid).is_err());
        c.position(invalid, 0, Err("invalid-utf8"));
    }
    // Bounds and source identity are data errors, including u64::MAX, never truncation.
    for (key, start, end, code) in [
        ("", 0, 1, "invalid-source-id"),
        ("packet@1", 2, 1, "invalid-range"),
        ("packet@1", 0, 4, "invalid-range"),
        ("packet@1", u64::MAX, u64::MAX, "invalid-range"),
    ] {
        for text_mode in [false, true] {
            let f = c.sym("invalid_location");
            let api = if text_mode {
                &c.library.text_location
            } else {
                &c.library.binary_location
            };
            let result = call(
                api,
                vec![],
                vec![text(key), bytes(&[7, 8, 9]), n(start), n(end)],
            );
            let test = c.outcome(result, Err(code));
            c.add(f, block(test));
        }
    }
    for (data, start, end) in [
        (vec![0xff, 0, 7], 0, 3),
        (vec![1, 2, 3], 1, 2),
        (vec![1, 2, 3], 3, 3),
        (vec![], 0, 0),
    ] {
        let f = c.sym("binary_location");
        let loc = c.sym("location");
        let l = c.library.clone();
        let v = c.unwrap(
            &f,
            call(
                &l.binary_location,
                vec![],
                vec![text("packet@1"), bytes(&data), n(start), n(end)],
            ),
        );
        let test = all(vec![
            eq(field(loc.read(), &l.location_source), text("packet@1")),
            eq(field(loc.read(), &l.location_start), n(start)),
            eq(field(loc.read(), &l.location_end), n(end)),
            eq(
                field(loc.read(), &l.location_text),
                e(ExprNode::None(l.text_range_type())),
            ),
            eq(
                field(loc.read(), &l.location_bytes),
                bytes(&data[start as usize..end as usize]),
            ),
        ]);
        c.add(f, BlockBuilder::new(o("binary")).bind(loc, v).yield_(test));
    }
    let f = c.sym("text_token_derived_and_detached");
    let loc = c.sym("location");
    let other = c.sym("other source");
    let token = c.sym("token");
    let derived = c.sym("derived");
    let detached = c.sym("detached");
    let l = c.library.clone();
    let v = c.unwrap(
        &f,
        call(
            &l.text_location,
            vec![],
            vec![
                text("source@revision-1"),
                bytes("α\r\n🙂z".as_bytes()),
                n(4),
                n(8),
            ],
        ),
    );
    let origins = e(ExprNode::Sequence {
        item: l.location_type(),
        values: vec![loc.read(), other.read(), loc.read()],
    });
    let position = |offset, line, column| {
        e(ExprNode::Record {
            ty: l.position_type(),
            fields: vec![
                (l.position_offset.id.clone(), n(offset)),
                (l.position_line.id.clone(), n(line)),
                (l.position_column.id.clone(), n(column)),
            ],
        })
    };
    let expected = e(ExprNode::Some(e(ExprNode::Record {
        ty: l.text_range_type(),
        fields: vec![
            (l.text_start.id.clone(), position(4, 2, 1)),
            (l.text_end.id.clone(), position(8, 2, 2)),
        ],
    })));
    let other_value = c.unwrap(
        &f,
        call(
            &l.binary_location,
            vec![],
            vec![text("packet@2"), bytes(&[0xff]), n(0), n(1)],
        ),
    );
    let body = BlockBuilder::new(o("token derivation"))
        .bind(loc.clone(), v)
        .bind(other, other_value)
        .bind(
            token.clone(),
            call(
                &l.make_token,
                vec![Type::String],
                vec![text("identifier"), origins.clone()],
            ),
        )
        .bind(
            derived.clone(),
            call(
                &l.derive_token,
                vec![Type::String, Type::Integer(IntegerType::U64)],
                vec![token.read(), n(42)],
            ),
        )
        .bind(
            detached.clone(),
            call(&l.detach_location, vec![], vec![loc.read()]),
        )
        .yield_(all(vec![
            eq(field(loc.read(), &l.location_text), expected),
            eq(field(loc.read(), &l.location_bytes), bytes("🙂".as_bytes())),
            eq(field(derived.read(), &l.token_value), n(42)),
            eq(field(derived.read(), &l.token_origins), origins),
            eq(detached.read(), loc.read()),
            eq(field(token.read(), &l.token_value), text("identifier")),
        ]));
    c.add(f, body);
    let f = c.sym("synthetic_token");
    let l = &c.library;
    let tok = call(
        &l.make_token,
        vec![Type::Bool],
        vec![
            boolean(true),
            e(ExprNode::Sequence {
                item: l.location_type(),
                values: vec![],
            }),
        ],
    );
    let test = eq(
        e(ExprNode::SequenceLength(field(tok, &l.token_origins))),
        n(0),
    );
    c.add(f, block(test));
    // Retention and explicit detachment are observed at the native ABI boundary.
    let shares = c.sym("shares");
    let a = c.sym("a");
    let b = c.sym("b");
    c.draft.functions.push(
        FunctionBuilder::new(
            shares.clone(),
            Signature {
                receiver: None,
                parameters: vec![
                    Parameter {
                        symbol: a,
                        ty: Type::RetainedBytes,
                        mode: ParameterMode::Value,
                    },
                    Parameter {
                        symbol: b,
                        ty: Type::RetainedBytes,
                        mode: ParameterMode::Value,
                    },
                ],
                result: Type::Bool,
                effects: Effects::default(),
            },
            Implementation::External(ContractKey {
                name: "test_shares".into(),
                version: 1,
            }),
        )
        .finish(),
    );
    for (start, end) in [(1, 2), (3, 3)] {
        let f = c.sym("retention");
        let input = c.sym("input");
        let loc = c.sym("location");
        let detached = c.sym("detached");
        let l = c.library.clone();
        let value = c.unwrap(
            &f,
            call(
                &l.binary_location,
                vec![],
                vec![text("snapshot@1"), input.read(), n(start), n(end)],
            ),
        );
        let body = BlockBuilder::new(o("retention"))
            .bind(input.clone(), bytes(&[7, 8, 9]))
            .bind(loc.clone(), value)
            .bind(
                detached.clone(),
                call(&l.detach_location, vec![], vec![loc.read()]),
            )
            .yield_(all(vec![
                call(
                    &shares,
                    vec![],
                    vec![input.read(), field(loc.read(), &l.location_bytes)],
                ),
                eq(
                    call(
                        &shares,
                        vec![],
                        vec![input.read(), field(detached.read(), &l.location_bytes)],
                    ),
                    boolean(false),
                ),
                eq(loc.read(), detached.read()),
            ]));
        c.add(f, body);
    }
    let count = c.functions.len();
    let (p, ids) = c.finish();
    support::native::verify(&p, &ids);
    println!("{count} independent cases passed on Rust, C#, TypeScript and Go");
}
