use std::collections::BTreeSet;

use super::*;
use crate::files::markdown_under;

#[test]
fn the_committed_references_match_their_sources() {
    let root = repo_root();
    for topic in &TOPICS {
        let generated = generate(&root, topic).unwrap_or_else(|error| panic!("{error}"));
        let committed =
            std::fs::read_to_string(root.join(DIR).join(topic.file)).unwrap_or_default();
        assert!(
            committed.replace("\r\n", "\n") == generated,
            "{DIR}/{} is stale; run `cargo xtask plugin-docs`",
            topic.file
        );
    }
}

#[test]
fn every_user_guide_page_belongs_to_one_topic() {
    let root = repo_root();
    let mut covered = Vec::new();
    for topic in &TOPICS {
        covered.extend(expand(&root, topic.sources).unwrap_or_else(|error| panic!("{error}")));
    }
    let unique: BTreeSet<&String> = covered.iter().collect();
    assert_eq!(
        unique.len(),
        covered.len(),
        "a page is in two topics: {covered:?}"
    );

    for page in markdown_under(&root, "docs/user-guide") {
        assert!(
            unique.contains(&page),
            "{page} is in no topic of xtask/src/plugin_docs.rs, so the bones-user plugin lacks it"
        );
    }
}

#[test]
fn no_reference_is_left_behind() {
    let root = repo_root();
    let entries = std::fs::read_dir(root.join(DIR)).unwrap();
    for entry in entries {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            is_known(&name),
            "{DIR}/{name} is neither hand-written nor generated; remove it"
        );
    }
}

#[test]
fn the_skill_points_at_every_reference() {
    let skill = std::fs::read_to_string(
        repo_root().join("apps/bones-engine-develop/bones-user/skills/bones/SKILL.md"),
    )
    .unwrap();
    for file in TOPICS.iter().map(|topic| topic.file).chain(HAND_WRITTEN) {
        assert!(
            skill.contains(&format!("references/{file}")),
            "SKILL.md does not link references/{file}"
        );
    }
}
