use song_output::*;

fn bytes(input: &[u8]) -> RetainedBytes {
    RetainedBytes::from_vec(input.to_vec())
}

#[test]
fn positions_match_unicode_scalar_boundaries() {
    for text in [
        "",
        "plain",
        "a\né",
        "α\r\n🙂z",
        "x\ry",
        "e\u{301}\t界",
        "\0\u{7f}\u{80}\u{7ff}\u{800}\u{ffff}\u{10000}\u{10ffff}",
    ] {
        let input = bytes(text.as_bytes());
        for offset in 0..=text.len() {
            let expected = if !text.is_char_boundary(offset) {
                Err("utf8-boundary")
            } else if text.as_bytes()[..offset].ends_with(b"\r")
                && text.as_bytes()[offset..].starts_with(b"\n")
            {
                Err("crlf-interior")
            } else {
                let prefix = &text[..offset];
                let line = prefix.bytes().filter(|&byte| byte == b'\n').count() as u64 + 1;
                let column = prefix.rsplit('\n').next().unwrap().chars().count() as u64 + 1;
                Ok((offset as u64, line, column))
            };
            let actual = text_position(input.clone(), offset as u64)
                .map(|p| (*p.get_offset(), *p.get_line(), *p.get_column()));
            assert_eq!(actual.as_ref().copied().map_err(String::as_str), expected);
        }
        assert_eq!(
            text_position(input.clone(), input.len() + 1)
                .err()
                .as_deref(),
            Some("invalid-range"),
        );
    }

    for malformed in [
        &[0x80][..],
        &[0xc0, 0x80],
        &[0xc2],
        &[0xe0, 0x9f, 0x80],
        &[0xed, 0xa0, 0x80],
        &[0xf0, 0x8f, 0xbf, 0xbf],
        &[0xf4, 0x90, 0x80, 0x80],
        &[0xf5, 0x80, 0x80, 0x80],
        &[b'a', 0xe2, 0x82],
        &[0xe2, b'x', 0xac],
    ] {
        assert!(std::str::from_utf8(malformed).is_err());
        assert_eq!(
            text_position(bytes(malformed), 0).err().as_deref(),
            Some("invalid-utf8"),
        );
    }
}

#[test]
fn ranges_retain_and_detach_bytes_and_tokens_keep_order() {
    let input = bytes("α\r\n🙂z".as_bytes());
    let source = String::from("text@1");
    for (key, start, end, error) in [
        ("", 2, 1, "invalid-source-id"),
        ("text@1", 2, 1, "invalid-range"),
        ("text@1", 0, 10, "invalid-range"),
        ("text@1", u64::MAX, u64::MAX, "invalid-range"),
    ] {
        for locate in [binary_location, text_location] {
            assert_eq!(
                locate(key.into(), input.clone(), start, end)
                    .err()
                    .as_deref(),
                Some(error),
            );
        }
    }
    let eof = binary_location(source.clone(), input.clone(), input.len(), input.len()).unwrap();
    assert!(eof.get_bytes().is_empty());
    assert!(eof.get_text().is_none());
    let raw = bytes(&[0xff, 0]);
    let binary = binary_location("raw@1".into(), raw, 0, 1).unwrap();
    assert_eq!(binary.get_bytes().as_slice(), &[0xff]);

    assert_eq!(
        text_location(source.clone(), input.clone(), 3, 5)
            .err()
            .as_deref(),
        Some("crlf-interior"),
    );
    assert_eq!(
        text_location(source.clone(), input.clone(), 4, 5)
            .err()
            .as_deref(),
        Some("utf8-boundary"),
    );
    let location = text_location(source.clone(), input.clone(), 4, 8).unwrap();
    assert_eq!(location.get_bytes().as_slice(), "🙂".as_bytes());
    assert!(location.get_bytes().shares_backing(&input));
    let detached = detach_location(location.clone());
    assert!(!detached.get_bytes().shares_backing(&input));
    assert_eq!(detached.get_bytes(), location.get_bytes());
    assert_eq!(detached.get_source(), &source);
    assert_eq!((*detached.get_start(), *detached.get_end()), (4, 8));
    let text = detached.get_text().as_ref().unwrap();
    assert_eq!(
        (*text.get_start().get_line(), *text.get_start().get_column()),
        (2, 1)
    );
    assert_eq!(
        (*text.get_end().get_line(), *text.get_end().get_column()),
        (2, 2)
    );
    assert!(token_round_trip(&location, &binary));
}

#[test]
fn custody_checks_identity_and_budgets_and_traces_in_authored_order() {
    let make_ref = |revision: &str, element: &str| {
        make_element_ref("file".into(), revision.into(), element.into()).unwrap()
    };
    let parent = make_ref("1", "node");
    let old = make_ref("0", "node");
    let child = make_ref("1", "child");
    let link =
        |role: &str, target: &ElementRef| make_relation(role.into(), target.clone()).unwrap();
    let loc = |key: &str| binary_location(key.into(), bytes(b"x"), 0, 1).unwrap();
    let kind = String::from("node");
    let older = make_entry(old.clone(), kind.clone(), vec![loc("old")], vec![]).unwrap();
    let earlier = make_entry(
        parent.clone(),
        kind.clone(),
        vec![loc("current")],
        vec![link("derived_from", &old)],
    )
    .unwrap();
    let later = make_entry(
        child.clone(),
        kind.clone(),
        vec![loc("child")],
        vec![
            link("derived_from", &parent),
            link("constructed_at", &old),
            link("emitted_from", &old),
            link("derived_from", &parent),
        ],
    )
    .unwrap();
    let entries = vec![older, earlier, later.clone()];
    assert_eq!(validate(entries.clone(), 3, 5), Ok(true));
    assert_eq!(validate(entries.clone(), 2, 5).into_error(), "entry-limit");
    assert_eq!(validate(entries.clone(), 3, 4).into_error(), "link-limit");
    let repeated = make_entry(old, kind.clone(), vec![], vec![]).unwrap();
    assert_eq!(
        validate(vec![repeated.clone(), repeated], 2, 0).into_error(),
        "duplicate-element",
    );
    assert_eq!(
        validate(vec![later], 1, 4).into_error(),
        "parent-not-earlier"
    );

    let sources = |locations: Vec<Location>| {
        locations
            .into_iter()
            .map(|l| l.get_source().clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        sources(trace_authored(entries.clone(), child.clone(), 6, 6).unwrap()),
        ["child", "current", "old", "old", "current", "old"],
    );
    assert_eq!(
        sources(trace_construction(entries.clone(), child.clone(), 3, 3).unwrap()),
        ["child", "old", "old"],
    );
    assert_eq!(
        sources(trace_origins(entries.clone(), child.clone(), vec![], 1, 1).unwrap()),
        ["child"],
    );
    assert_eq!(
        trace_authored(entries.clone(), child.clone(), 5, 6).into_error(),
        "trace-limit"
    );
    assert_eq!(
        trace_authored(entries.clone(), child.clone(), 6, 5).into_error(),
        "origin-limit"
    );
    assert_eq!(
        trace_authored(entries, make_ref("2", "node"), 1, 1).into_error(),
        "unknown-element",
    );

    let empty = String::new();
    assert_eq!(
        make_element_ref(empty.clone(), kind.clone(), kind.clone()).into_error(),
        "invalid-identity"
    );
    assert_eq!(
        make_relation(empty.clone(), parent.clone()).into_error(),
        "invalid-identity"
    );
    assert_eq!(
        make_entry(parent.clone(), empty.clone(), vec![], vec![]).into_error(),
        "invalid-identity"
    );
    let bad_link = unchecked_relation(&empty, &parent);
    let malformed = unchecked_entry(&child, &kind, &vec![bad_link]);
    assert_eq!(
        trace_authored(vec![malformed], child, 0, 0).into_error(),
        "invalid-role"
    );
}

trait OutcomeError {
    fn into_error(self) -> String;
}

impl<T> OutcomeError for Result<T, String> {
    fn into_error(self) -> String {
        self.err().expect("expected a provenance error")
    }
}
