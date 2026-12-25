use super::*;

#[test]
fn topic_names_become_type_names() {
    assert_eq!(type_name("gfx/draw-rect"), "GfxDrawRect");
    assert_eq!(type_name("core/extensions/load"), "CoreExtensionsLoad");
}

#[test]
fn unions_and_sequences_are_left_out() {
    let generated = render(&serde_json::from_str(crate::WIRE_FORMAT).unwrap());
    assert!(generated.contains("\"input/key-down\": InputKeyDown;"));
    assert!(!generated.contains("\"game-core/entity-op\""));
    assert!(!generated.contains("\"ui/spec\""));
}
