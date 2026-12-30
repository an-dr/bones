use super::*;

#[test]
fn names_become_type_names() {
    assert_eq!(type_name("gfx/draw-rect"), "GfxDrawRect");
    assert_eq!(type_name("core/extensions/load"), "CoreExtensionsLoad");
    assert_eq!(type_name("ui/spec:text-edit"), "UiSpecTextEdit");
}

#[test]
fn every_topic_endpoint_reply_and_type_has_a_layout() {
    let spec: Spec = serde_json::from_str(crate::WIRE_FORMAT).unwrap();
    let generated = render(&spec);
    for (name, _, _) in spec.layouts() {
        let message = format!("\n  \"{name}\": {};\n", type_name(&name));
        assert!(generated.contains(&message), "{name} is not in messages.ts");
    }
}

#[test]
fn a_union_and_a_list_become_types_and_the_count_is_left_out() {
    let spec: Spec = serde_json::from_str(crate::WIRE_FORMAT).unwrap();
    let generated = render(&spec);
    assert!(generated.contains(
        "  /** container */\n  | { node: 0; id: number; children: UiSpecNode[]; } & UiSpecLayout\n"
    ));
    assert!(generated.contains("[\"count\", { count: \"children\" }]"));
}
