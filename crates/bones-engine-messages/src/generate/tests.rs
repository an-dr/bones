use super::*;

#[test]
fn every_generated_file_is_current() {
    let stale = stale(directory()).unwrap_or_else(|error| panic!("{error}"));
    let paths: Vec<&str> = stale.iter().map(|(path, _)| *path).collect();
    assert!(
        paths.is_empty(),
        "{} out of date; run `cargo wit update` and review the diff",
        paths.join(", ")
    );
}

/// A copy of this directory's sources, without its generated files.
fn sources() -> tempfile::TempDir {
    let copy = tempfile::tempdir().unwrap();
    for dir in ["docs", "typescript", "vectors"] {
        std::fs::create_dir(copy.path().join(dir)).unwrap();
    }
    for file in [SPEC, VECTORS] {
        std::fs::copy(directory().join(file), copy.path().join(file)).unwrap();
    }
    copy
}

#[test]
fn update_writes_missing_and_edited_files_and_nothing_else() {
    let copy = sources();
    let all: Vec<&str> = files(copy.path()).unwrap().iter().map(|f| f.0).collect();
    assert_eq!(update(copy.path()).unwrap(), all);
    assert!(update(copy.path()).unwrap().is_empty());

    let edited = copy.path().join(all[0]);
    let text = std::fs::read_to_string(&edited).unwrap();
    std::fs::write(&edited, text.replace('\n', "\r\n")).unwrap();
    assert!(
        stale(copy.path()).unwrap().is_empty(),
        "CRLF is not an edit"
    );
    std::fs::write(&edited, "edited by hand").unwrap();
    assert_eq!(stale(copy.path()).unwrap().len(), 1);
    assert_eq!(update(copy.path()).unwrap(), [all[0]]);
    assert_eq!(std::fs::read_to_string(&edited).unwrap(), text);
}

#[test]
fn a_vector_is_appended_once_and_no_line_changes() {
    let copy = sources();
    let vectors = || std::fs::read_to_string(copy.path().join(VECTORS)).unwrap();
    let before = vectors();
    let line = add_vector(copy.path(), "input/key-down", r#"{"key": "F12"}"#).unwrap();
    assert_eq!(line, "input/key-down 463132 key=F12");
    let after = vectors();
    assert!(after.starts_with(&before));
    assert_eq!(after.lines().last(), Some(line.as_str()));
    let again = add_vector(copy.path(), "input/key-down", r#"{"key": "F12"}"#).unwrap_err();
    assert!(again.contains("already has"), "{again}");
    let same_bytes = add_vector(
        copy.path(),
        "instance/launched",
        r#"{"cwd": "/home/me", "args": ["--x", "y"]}"#,
    )
    .unwrap_err();
    assert!(same_bytes.contains("already has"), "{same_bytes}");
    assert_eq!(vectors(), after);
}

#[test]
fn an_inconsistent_specification_writes_nothing() {
    let copy = sources();
    std::fs::write(copy.path().join(VECTORS), "no/such-topic 00 a=0\n").unwrap();
    let error = update(copy.path()).unwrap_err();
    assert!(error.contains("no/such-topic"), "{error}");
    assert!(!copy.path().join("docs/wire-format.md").exists());
}

/// A one-entry specification with `payload` as its payload.
fn spec_with(topic: &str, payload: &str, types: &str) -> Spec {
    let json = format!(
        r#"{{"title": "t", "introduction": "",
            "sections": [{{"heading": "Primitives", "markdown": "", "primitives": [
                {{"name": "u8", "size": "1", "encoding": ""}},
                {{"name": "u16", "size": "2", "encoding": ""}},
                {{"name": "str", "size": "2 + n", "encoding": ""}}]}}],
            "groups": [{{"name": "t/*", "entries": [
                {{"topics": ["{topic}"], "payload": {payload}, "types": [{types}]}}]}}],
            "closing": []}}"#
    );
    serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn field_names_differing_from_the_vector_are_an_error() {
    let spec = spec_with("t/x", r#"{"fields": [{"name": "a", "type": "u8"}]}"#, "");
    let error = check::check(&spec, &vector::parse("t/x 01 b=1\n")).unwrap_err();
    assert!(error.contains("t/x") && error.contains("[a]"), "{error}");
}

#[test]
fn a_union_is_checked_against_the_variant_its_tag_names() {
    let spec = spec_with(
        "t/x",
        r#"{"fields": [{"name": "id", "type": "u8"}],
            "union": {"tag": "tag", "variants": [
                {"tag": 0, "name": "on", "fields": [{"name": "level", "type": "u8"}]},
                {"tag": 1, "name": "off"}]}}"#,
        "",
    );
    let vectors = vector::parse("t/x 070003 id=7;tag=0;level=3\nt/x 0701 id=7;tag=1\n");
    check::check(&spec, &vectors).unwrap();
    let wrong = vector::parse("t/x 0701 id=7;tag=1;level=3\n");
    assert!(check::check(&spec, &wrong).is_err());
}

#[test]
fn a_defined_type_is_expanded_in_place_and_a_count_may_be_left_out() {
    let spec = spec_with(
        "t/x",
        r#"{"fields": [{"name": "head", "type": "pair"}, {"name": "n", "type": "u16"},
            {"name": "items", "type": {"list": "str", "count": "n"}}]}"#,
        r#"{"name": "pair", "payload": {"fields": [
            {"name": "a", "type": "u8"}, {"name": "b", "type": "u8"}]}}"#,
    );
    let vectors = vector::parse("t/x - a=1;b=2;items=x\nt/x - a=1;b=2;n=1;items=x\n");
    check::check(&spec, &vectors).unwrap();
}

#[test]
fn an_unknown_type_and_a_missing_count_are_errors() {
    let spec = spec_with(
        "t/x",
        r#"{"fields": [{"name": "a", "type": "u64"},
            {"name": "items", "type": {"list": "str", "count": "n"}}]}"#,
        "",
    );
    let error = check::check(&spec, &Default::default()).unwrap_err();
    assert!(error.contains("unknown type 'u64'"), "{error}");
    assert!(error.contains("not an earlier u16"), "{error}");
}

#[test]
fn a_payload_without_a_vector_is_named() {
    let spec = spec_with(
        "t/x",
        r#"{"fields": [{"name": "props", "type": "str"}]}"#,
        r#"{"name": "inside", "payload": {"fields": [{"name": "a", "type": "u8"}]}}"#,
    );
    let vectors = vector::parse("t/x 0000 props=\n");
    let error = check::check_coverage(&spec, &vectors).unwrap_err();
    assert!(error.contains("for t/x:inside;"), "{error}");
}

#[test]
fn a_vector_for_an_unspecified_topic_is_an_error() {
    let spec = spec_with("t/x", r#"{"fields": []}"#, "");
    let error = check::check(&spec, &vector::parse("t/y - (no fields)\n")).unwrap_err();
    assert!(error.contains("t/y"), "{error}");
}

#[test]
fn shared_fields_render_on_one_row_and_values_after_the_meaning() {
    let spec = spec_with(
        "t/x",
        r#"{"fields": [{"name": "r", "type": "u8", "meaning": "color"},
            {"name": "g", "type": "u8", "meaning": "color"}, {"name": "layer", "type": "u8"},
            {"name": "mode", "type": "u8", "meaning": "how", "values": [
                {"value": 0, "name": "off"}, {"value": 1, "name": "on"}]}]}"#,
        "",
    );
    let markdown = render::render(&spec);
    assert!(
        markdown.contains("| `r`, `g` | `u8` each | color |"),
        "{markdown}"
    );
    assert!(markdown.contains("| `layer` | `u8` | |"), "{markdown}");
    assert!(
        markdown.contains("| `mode` | `u8` | how: `0` off, `1` on |"),
        "{markdown}"
    );
}

#[test]
fn an_empty_payload_says_so() {
    let markdown = render::render(&spec_with("t/x", r#"{"fields": []}"#, ""));
    assert!(
        markdown.contains("### `t/x`\n\nEmpty payload, zero bytes."),
        "{markdown}"
    );
}
