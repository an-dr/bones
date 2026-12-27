use std::path::PathBuf;

use super::frontmatter::Frontmatter;
use super::*;

fn skill(header: &str) -> crate::Result<Skill> {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("demo");
    std::fs::create_dir(&path).unwrap();
    std::fs::write(path.join("SKILL.md"), header).unwrap();
    Skill::read(&path)
}

#[test]
fn a_header_gives_plain_quoted_folded_and_nested_values() {
    let header = Frontmatter::parse(
        "---\r\nname: demo\r\ndescription: >-\r\n  Use it: always,\r\n  or never.\r\nlicense: \"MIT\"\r\nmetadata:\r\n  author: me\r\n  previous-names: old older\r\n---\r\nname: body\r\n",
    )
    .unwrap();
    assert_eq!(header.get("name"), Some("demo"));
    assert_eq!(header.get("description"), Some("Use it: always, or never."));
    assert_eq!(header.get("license"), Some("MIT"));
    assert_eq!(header.get("metadata.previous-names"), Some("old older"));
    assert_eq!(header.get("author"), None);
}

#[test]
fn a_skill_a_tool_could_not_load_says_why() {
    for (header, problem) in [
        ("# Demo", "no header"),
        ("---\ndescription: x\n---\n", "no name"),
        ("---\nname: demo\n---\n", "no description"),
        (
            "---\nname: other\ndescription: x\n---\n",
            "differs from its folder",
        ),
        ("---\nname: ../demo\ndescription: x\n---\n", "is invalid"),
    ] {
        let error = skill(header).unwrap_err();
        assert!(error.problem.contains(problem), "{error}");
    }
    let long = format!("---\nname: demo\ndescription: {}\n---\n", "x".repeat(1025));
    assert!(skill(&long).is_err());
}

#[test]
fn the_plugins_of_this_repository_are_readable() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let user = Plugin::read(&repo.join("apps/bones-engine-develop/bones-user")).unwrap();
    assert_eq!(user.name, "bones-user");
    assert_eq!(user.skills[0].name, "bones");
    let root = repo.join("agent-plugins");
    let lone = Plugin::read(&root.join("bones-dev/skills/bones-dev")).unwrap();
    assert_eq!((lone.name.as_str(), lone.skills.len()), ("bones-dev", 1));
    assert!(Plugin::read(&root).is_err());
}
