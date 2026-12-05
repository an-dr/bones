use super::*;
use crate::process::repo_root;

#[test]
fn the_user_guide_names_every_topic_and_feature() {
    let missing = missing(&repo_root());
    assert!(
        missing.is_empty(),
        "the user guide names none of these; document each on the page of the module that owns it, \
         or excuse it in NOT_IN_GUIDE in xtask/src/docs_coverage.rs:\n  {}",
        missing.join("\n  ")
    );
}

#[test]
fn every_excuse_names_something_that_exists() {
    let root = repo_root();
    let known: Vec<String> = wire_names(&root)
        .into_iter()
        .chain(kernel_features(&root))
        .collect();
    for (name, _) in NOT_IN_GUIDE {
        assert!(
            known.iter().any(|known| known == name),
            "NOT_IN_GUIDE lists {name}, which no longer exists"
        );
    }
}

#[test]
fn the_rule_reads_a_topics_table_by_its_prefix() {
    let pages = vec!["| Topic |\n| `audio/load-sound` |\n| `play-sound` |".to_string()];
    assert!(is_named("audio/play-sound", &pages));
    assert!(is_named("audio/load-sound", &pages));
    assert!(!is_named("states/play-sound", &pages));
    assert!(!is_named("audio/stop-music", &pages));
}

#[test]
fn the_specification_and_manifest_are_read() {
    let root = repo_root();
    assert!(wire_names(&root).iter().any(|name| name == "core/tick"));
    assert!(kernel_features(&root)
        .iter()
        .any(|name| name == "presentation"));
}
