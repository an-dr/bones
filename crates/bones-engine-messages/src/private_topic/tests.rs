use super::*;

#[test]
fn a_private_message_has_a_topic_for_each_extension() {
    for short in PRIVATE {
        let topic = for_extension("notes", short).unwrap();
        assert_eq!(split(&topic), Some(("notes", *short)), "{topic}");
        assert_eq!(super::short(&topic), *short);
    }
    assert_eq!(
        for_extension("notes", "ui/clicked").as_deref(),
        Some("ui/notes/clicked")
    );
}

#[test]
fn every_other_topic_stays_as_it_is() {
    for topic in [
        "ui/spec",
        "ui/notes/spec",
        "ui//clicked",
        "ui/*/clicked",
        "ui/a/b/clicked",
        "os/notes/dialog",
        "notes/ui/clicked",
        "core/tick",
        "",
    ] {
        assert_eq!(split(topic), None, "{topic}");
        assert_eq!(super::short(topic), topic);
    }
    assert_eq!(for_extension("notes", "ui/spec"), None);
    assert_eq!(for_extension("notes", "input/text"), None);
}

#[cfg(feature = "json")]
#[test]
fn the_specification_marks_the_same_messages() {
    let spec: serde_json::Value = serde_json::from_str(crate::WIRE_FORMAT).unwrap();
    let mut marked: Vec<&str> = spec["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|group| group["entries"].as_array().unwrap())
        .filter(|entry| entry["private"] == true)
        .flat_map(|entry| entry["topics"].as_array().unwrap())
        .map(|topic| topic.as_str().unwrap())
        .collect();
    let mut known = PRIVATE.to_vec();
    marked.sort_unstable();
    known.sort_unstable();
    assert_eq!(marked, known);
}
