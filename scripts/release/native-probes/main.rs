use core_diag::{
    {{constructors}}
};
use core_diag::{render_human, render_json};
use provenance::{make_element_ref, make_entry, text_location, text_position, trace_authored};

fn main() {
    let bytes = {{bytes_from_vec}}("é\r\nsecond".as_bytes().to_vec());
    assert!(text_position(bytes.clone(), 1).is_err());
    assert!(text_position(bytes.clone(), 3).is_err());
    let location = text_location("source@1".into(), bytes.clone(), 0, 2).unwrap();
    let element = make_element_ref("artifact".into(), "1".into(), "node".into()).unwrap();
    let entry = make_entry(
        element.clone(),
        "token".into(),
        vec![location.clone()],
        vec![],
    )
    .unwrap();
    assert_eq!(trace_authored(vec![entry], element, 1, 1).unwrap().len(), 1);
    let message = make_message("example".into(), None, vec![]);
    let diagnostic = make_diagnostic(
        "error".into(),
        None,
        message,
        Some(location),
        vec![],
        vec![],
        vec![],
    );
    let set = make_diagnostic_set(vec![diagnostic]);
    let snapshots = vec![make_source_snapshot("source@1".into(), bytes)];
    let human = render_human(set.clone(), snapshots.clone()).unwrap();
    assert_eq!(human, "error: example\n  --> source@1:1:1\n  | é");
    assert!(render_json(set.clone(), snapshots)
        .unwrap()
        .contains("\"source_line\":\"é\""));
    let malformed = vec![make_source_snapshot(
        "source@1".into(),
        {{bytes_from_vec}}(vec![0xff, 0xff]),
    )];
    assert_eq!(render_human(set, malformed).unwrap_err(), "invalid-utf8");
}
