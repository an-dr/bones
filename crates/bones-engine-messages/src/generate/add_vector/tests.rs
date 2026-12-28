use super::*;
use crate::{VECTORS, WIRE_FORMAT};

fn added(topic: &str, values: &str) -> Result<String> {
    let spec: Spec = serde_json::from_str(WIRE_FORMAT).unwrap();
    line(&spec, &Catalogue::load(), topic, values)
}

#[test]
fn values_become_the_line_the_file_already_has() {
    for (topic, values) in [
        ("input/key-down", r#"{"key": "A"}"#),
        ("window/close-requested", "{}"),
        ("input/mouse-down", r#"{"y": -3, "x": 12.5, "button": 1}"#),
        ("input/mouse-wheel", r#"{"x": 0.0, "y": 1.0}"#),
        ("gfx/load-sprite", r#"{"id": 1, "png_bytes": "89504E47"}"#),
        (
            "game-core/entity-op",
            r#"{"tag": 12, "amplitude": 4, "duration": 0.25}"#,
        ),
        ("web", r#"{"tag": 1, "panel": "main"}"#),
    ] {
        let line = added(topic, values).unwrap();
        assert!(VECTORS.lines().any(|known| known == line), "{line}");
    }
}

#[test]
fn a_rounded_float_is_written_as_given() {
    let line = added(
        "game-effects/fade",
        r#"{"r":0,"g":0,"b":0,"a":9,"duration":0.1}"#,
    )
    .unwrap();
    assert!(line.ends_with("duration=0.1"), "{line}");
}

#[test]
fn a_list_and_a_nested_shape_are_written_without_their_counts() {
    let line = added("instance/launched", r#"{"cwd": "/", "args": ["--x", "y"]}"#).unwrap();
    assert!(line.ends_with(" cwd=/;args=--x,y"), "{line}");
    let grid = r#"{"root": 1, "node": 0, "id": 0, "layout": 5, "columns": 2, "children": []}"#;
    let line = added("ui/spec", grid).unwrap();
    assert!(
        line.contains(r#" root=1;body={"children":[],"columns":2,"#),
        "{line}"
    );
}

#[test]
fn a_missing_a_misspelt_and_an_unwritable_value_are_errors() {
    let missing = added("input/key-down", "{}").unwrap_err();
    assert!(missing.contains("'key'"), "{missing}");
    let misspelt = added("input/key-down", r#"{"key": "A", "kye": "B"}"#).unwrap_err();
    assert!(misspelt.contains("'kye'"), "{misspelt}");
    let unwritable = added("input/key-down", r#"{"key": "a;b"}"#).unwrap_err();
    assert!(unwritable.contains("input/key-down.key"), "{unwritable}");
    let unknown = added("app/score", "{}").unwrap_err();
    assert!(unknown.contains("not a core topic"), "{unknown}");
}

#[test]
fn a_comma_in_a_string_list_a_nested_unknown_field_and_an_infinite_float_are_errors() {
    let comma = added("instance/launched", r#"{"cwd": "/", "args": ["a,b"]}"#).unwrap_err();
    assert!(comma.contains("','"), "{comma}");

    let nested = added(
        "tray/menu",
        r#"{"tooltip": "App", "items": [{"id": "show", "label": "Show", "kind": 1, "enabled": true, "checked": true, "extra": 1}]}"#,
    )
    .unwrap_err();
    assert!(nested.contains("'extra'"), "{nested}");

    let overflow = added("core/tick", r#"{"dt": 1e40}"#).unwrap_err();
    assert!(overflow.contains("overflows f32"), "{overflow}");
}
