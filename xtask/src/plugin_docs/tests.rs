use std::collections::BTreeSet;
use std::path::Path;

use super::*;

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

    let mut pages = Vec::new();
    collect_markdown(&root, Path::new("docs/user-guide"), &mut pages);
    for page in pages {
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
    let skill =
        std::fs::read_to_string(repo_root().join("agent-plugins/bones-user/skills/bones/SKILL.md"))
            .unwrap();
    for file in TOPICS.iter().map(|topic| topic.file).chain(HAND_WRITTEN) {
        assert!(
            skill.contains(&format!("references/{file}")),
            "SKILL.md does not link references/{file}"
        );
    }
}

/// Every Markdown file under `dir`, as a path relative to `root` with `/`.
fn collect_markdown(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for entry in std::fs::read_dir(root.join(dir)).unwrap() {
        let entry = entry.unwrap();
        let relative = dir.join(entry.file_name());
        if entry.path().is_dir() {
            collect_markdown(root, &relative, out);
        } else if relative
            .extension()
            .is_some_and(|extension| extension == "md")
        {
            out.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}
