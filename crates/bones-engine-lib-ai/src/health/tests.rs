use std::path::Path;

use super::*;
use crate::{directory_link, set_section, Lifetime, Section, SkillsFolder, Tool};

fn write_skill(home: &Path, tool: Tool, name: &str, body: &str) {
    let folder = SkillsFolder::of_tool_in(tool, home).path().join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let text = format!("---\nname: {name}\ndescription: x\n---\n{body}");
    std::fs::write(folder.join("SKILL.md"), text).unwrap();
}

fn kinds(findings: &[Finding]) -> Vec<FindingKind> {
    findings.iter().map(|finding| finding.kind).collect()
}

#[test]
fn the_same_skill_in_two_tools_is_fine_and_a_different_one_is_not() {
    let home = tempfile::tempdir().unwrap();
    write_skill(home.path(), Tool::ClaudeCode, "one", "same");
    write_skill(home.path(), Tool::Codex, "one", "same");
    assert_eq!(check_tools(home.path()), []);
    write_skill(home.path(), Tool::Codex, "one", "other");
    let findings = check_tools(home.path());
    assert_eq!(kinds(&findings), [FindingKind::DifferingSkill]);
    assert!(findings[0].problem.contains("Claude Code"));
}

#[test]
fn broken_links_and_unloadable_skills_are_found() {
    let home = tempfile::tempdir().unwrap();
    write_skill(home.path(), Tool::Codex, "fine", "");
    let folder = SkillsFolder::of_tool_in(Tool::Codex, home.path());
    let headerless = folder.path().join("headerless");
    std::fs::create_dir(&headerless).unwrap();
    std::fs::write(headerless.join("SKILL.md"), "no header").unwrap();
    let target = home.path().join("target");
    std::fs::create_dir(&target).unwrap();
    directory_link::create(&crate::NativeHost, &target, &folder.path().join("gone")).unwrap();
    std::fs::remove_dir(&target).unwrap();
    assert_eq!(
        kinds(&check_tools(home.path())),
        [FindingKind::BrokenLink, FindingKind::InvalidSkill]
    );
}

#[test]
fn a_folder_without_a_skill_is_reported_only_when_one_was_installed_there() {
    let home = tempfile::tempdir().unwrap();
    let folder = SkillsFolder::of_tool_in(Tool::ClaudeCode, home.path());
    write_skill(home.path(), Tool::ClaudeCode, "synced/account/one", "");
    std::fs::create_dir(folder.path().join(".system")).unwrap();
    assert_eq!(check_tools(home.path()), []);
    let damaged = folder.path().join("damaged");
    std::fs::create_dir(&damaged).unwrap();
    std::fs::write(damaged.join(crate::setup::RECEIPT), "{}").unwrap();
    assert_eq!(
        kinds(&check_tools(home.path())),
        [FindingKind::InvalidSkill]
    );
}

#[test]
fn a_temporary_section_is_found_by_its_id_and_a_permanent_one_is_fine() {
    let root = tempfile::tempdir().unwrap();
    for (id, lifetime) in [
        ("migration", Lifetime::Temporary),
        ("rules", Lifetime::Permanent),
    ] {
        let section = Section {
            id: id.to_string(),
            lifetime,
            text: "## Read this".to_string(),
        };
        set_section(&root.path().join("AGENTS.md"), &section).unwrap();
    }
    let findings = check_workspace(root.path());
    assert_eq!(kinds(&findings), [FindingKind::LeftoverSection]);
    assert_eq!(findings[0].section.as_deref(), Some("migration"));
}
