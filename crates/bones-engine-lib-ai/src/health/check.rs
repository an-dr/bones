use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{Finding, FindingKind};
use crate::host::{self, Host};
use crate::portable_path::{self, path_str};
use crate::setup::RECEIPT;
use crate::{
    content_hash, directory_link, read_sections_with, Lifetime, Skill, SkillsFolder, Tool,
};

/// What is wrong with the skills of every tool in the user's `home`.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn check_tools(home: &Path) -> Vec<Finding> {
    check_tools_with(&crate::NativeHost, home)
}

/// [`check_tools`] using an explicit [`Host`].
pub fn check_tools_with(host: &dyn Host, home: &Path) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut seen: BTreeMap<String, (Tool, String)> = BTreeMap::new();
    for tool in Tool::ALL {
        let folder = SkillsFolder::of_tool_in_with(host, tool, home);
        for path in check_skills(host, folder.path(), &mut findings) {
            let name = portable_path::file_name(&path_str(&path), host.path_style())
                .unwrap_or_default()
                .to_string();
            let Ok(hash) = content_hash::of_folder(host, &path, &[RECEIPT]) else {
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
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn check_workspace(root: &Path) -> Vec<Finding> {
    check_workspace_with(&crate::NativeHost, root)
}

/// [`check_workspace`] using an explicit [`Host`].
pub fn check_workspace_with(host: &dyn Host, root: &Path) -> Vec<Finding> {
    let root_str = path_str(root);
    let style = host.path_style();
    let mut findings = Vec::new();
    let skills_dir = PathBuf::from(portable_path::join(&root_str, ".ai/skills", style));
    check_skills(host, &skills_dir, &mut findings);
    for name in ["AGENTS.md", "CLAUDE.md"] {
        let path = PathBuf::from(portable_path::join(&root_str, name, style));
        let sections = match read_sections_with(host, &path) {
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
fn check_skills(host: &dyn Host, folder: &Path, findings: &mut Vec<Finding>) -> Vec<PathBuf> {
    let folder_str = path_str(folder);
    let style = host.path_style();
    let mut paths: Vec<PathBuf> = host
        .read_dir(&folder_str)
        .into_iter()
        .flatten()
        // Tools keep folders of their own there, such as Codex's `.system`.
        .filter(|entry| !entry.name.starts_with('.'))
        .map(|entry| PathBuf::from(portable_path::join(&folder_str, &entry.name, style)))
        .collect();
    paths.sort();
    paths.retain(|path| {
        let path_s = path_str(path);
        if directory_link::is_link(host, path) && !host::exists(host, &path_s) {
            let target = directory_link::target(host, path).unwrap_or_default();
            findings.push(Finding {
                kind: FindingKind::BrokenLink,
                path: path.clone(),
                problem: format!("points at {}, which does not exist", target.display()),
                fix: "install the skill again, or delete the link".to_string(),
                section: None,
            });
            return false;
        }
        if !host::is_dir(host, &path_s) || !is_meant_as_skill(host, &path_s) {
            return false;
        }
        let read = Skill::read_with(host, path);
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
fn is_meant_as_skill(host: &dyn Host, folder: &str) -> bool {
    let style = host.path_style();
    ["SKILL.md", RECEIPT]
        .iter()
        .any(|file| host::symlink_exists(host, &portable_path::join(folder, file, style)))
}
