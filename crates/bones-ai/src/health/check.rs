use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{Finding, FindingKind};
use crate::setup::RECEIPT;
use crate::{content_hash, directory_link, read_sections, Lifetime, Skill, SkillsFolder, Tool};

/// What is wrong with the skills of every tool in the user's `home`.
pub fn check_tools(home: &Path) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut seen: BTreeMap<String, (Tool, String)> = BTreeMap::new();
    for tool in Tool::ALL {
        let folder = SkillsFolder::of_tool_in(tool, home);
        for path in check_skills(folder.path(), &mut findings) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let name = name.into_owned();
            let Ok(hash) = content_hash::of_folder(&path, &[RECEIPT]) else {
                continue;
            };
            match seen.get(&name) {
                Some((other, known)) if *known != hash => findings.push(Finding {
                    kind: FindingKind::DifferingSkill,
                    problem: format!("{} has a different skill named '{name}'", other.name()),
                    fix: "update the older one, or rename one of them".to_string(),
                    section: None,
                    path,
                }),
                Some(_) => {}
                None => drop(seen.insert(name, (tool, hash))),
            }
        }
    }
    findings
}

/// What is wrong with the AI files of the workspace at `root`.
pub fn check_workspace(root: &Path) -> Vec<Finding> {
    let mut findings = Vec::new();
    check_skills(&root.join(".ai").join("skills"), &mut findings);
    for name in ["AGENTS.md", "CLAUDE.md"] {
        let path = root.join(name);
        let sections = match read_sections(&path) {
            Ok(sections) => sections,
            Err(error) => {
                findings.push(Finding {
                    kind: FindingKind::BrokenSection,
                    path,
                    problem: error.problem,
                    fix: "make every begin marker have one end marker with its id".to_string(),
                    section: None,
                });
                continue;
            }
        };
        let leftover = sections
            .into_iter()
            .filter(|section| section.lifetime == Lifetime::Temporary);
        findings.extend(leftover.map(|section| Finding {
            kind: FindingKind::LeftoverSection,
            path: path.clone(),
            problem: format!(
                "line {}: the temporary section '{}' is still there",
                section.line, section.id
            ),
            fix: "remove the section once the work it is about is finished".to_string(),
            section: Some(section.id),
        }));
    }
    findings
}

/// Reports what is wrong in one skills folder and gives the skills that are
/// fine.
fn check_skills(folder: &Path, findings: &mut Vec<Finding>) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        // Tools keep folders of their own there, such as Codex's `.system`.
        .filter(|path| {
            let name = path.file_name().unwrap_or_default();
            !name.to_string_lossy().starts_with('.')
        })
        .collect();
    paths.sort();
    paths.retain(|path| {
        if directory_link::is_link(path) && !path.exists() {
            let target = directory_link::target(path).unwrap_or_default();
            findings.push(Finding {
                kind: FindingKind::BrokenLink,
                path: path.clone(),
                problem: format!("points at {}, which does not exist", target.display()),
                fix: "install the skill again, or delete the link".to_string(),
                section: None,
            });
            return false;
        }
        if !path.is_dir() || !is_meant_as_skill(path) {
            return false;
        }
        let read = Skill::read(path);
        if let Err(error) = &read {
            findings.push(Finding {
                kind: FindingKind::InvalidSkill,
                path: error.path.clone(),
                problem: error.problem.clone(),
                fix: "correct the skill, or delete its folder".to_string(),
                section: None,
            });
        }
        read.is_ok()
    });
    paths
}

/// Whether a folder is a skill, or one installed here that lost its
/// `SKILL.md`. Any other folder belongs to the tool, such as Claude Code's
/// `synced`, which holds the skills of the user's account.
fn is_meant_as_skill(folder: &Path) -> bool {
    ["SKILL.md", RECEIPT]
        .iter()
        .any(|file| folder.join(file).symlink_metadata().is_ok())
}
