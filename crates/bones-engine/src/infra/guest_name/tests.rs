use super::*;
use crate::infra::bus::Respond;
use std::path::Path;
use std::sync::Arc;

struct Silent;

impl Respond for Silent {
    fn respond(&self, _sender: &str, _payload: &[u8]) -> Option<Vec<u8>> {
        None
    }
}

#[test]
fn a_plain_name_is_allowed() {
    for name in ["pong", "notes_demo", "level-2", "7"] {
        assert_eq!(check(name, &Registry::new()), Ok(()), "{name}");
    }
}

#[test]
fn other_characters_are_refused() {
    for name in [
        "", "Notes", "my notes", "a/b", "a:b", "a*", "..", "a.b", "é",
    ] {
        assert!(check(name, &Registry::new()).is_err(), "{name}");
    }
}

#[test]
fn a_name_of_a_windows_device_is_refused() {
    for name in ["con", "prn", "aux", "nul", "com1", "lpt9"] {
        let error = check(name, &Registry::new()).unwrap_err();
        assert!(error.contains("device"), "{error}");
    }
    for name in ["console", "com", "com10", "lpt", "null"] {
        assert_eq!(check(name, &Registry::new()), Ok(()), "{name}");
    }
}

#[test]
fn a_name_in_use_is_refused_whatever_its_case() {
    let registry = Registry::new();
    registry.insert("Shop", Arc::new(Silent));
    let error = check("shop", &registry).unwrap_err();
    assert!(error.contains("in use"), "{error}");
}

#[test]
fn every_endpoint_and_sender_of_the_engine_is_reserved() {
    let mut found = Vec::new();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for source in ["bones-engine/src", "bones-engine-messages/src"] {
        collect(&crates.join(source), &mut found);
    }
    for known in ["devtools", "runner", "renderer", "audio"] {
        assert!(found.iter().any(|name| name == known), "{known}: {found:?}");
    }
    for name in found {
        assert!(
            catalogue::is_engine_name(&name),
            "'{name}' is missing from ENGINE_NAMES"
        );
    }
}

/// Every name written in the sources, outside tests and comments: the value of
/// an `ENDPOINT`, `SENDER`, or `NAME` constant, the sender of a published
/// message, and what the `name` of a module returns.
fn collect(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() && !path.ends_with("tests") {
            collect(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") && !path.ends_with("tests.rs") {
            let text = std::fs::read_to_string(&path).unwrap();
            let mut previous = "";
            for line in text.lines().map(str::trim_start) {
                let names_a_part = [
                    "ENDPOINT: &str = \"",
                    "SENDER: &str = \"",
                    " NAME: &str = \"",
                    "publish_message(\"",
                ]
                .iter()
                .any(|start| line.contains(start))
                    || (previous.starts_with("fn name(&self) -> &") && line.starts_with('"'));
                if let (true, false, Some(name)) =
                    (names_a_part, line.starts_with("//"), line.split('"').nth(1))
                {
                    found.push(name.to_owned());
                }
                previous = line;
            }
        }
    }
}
