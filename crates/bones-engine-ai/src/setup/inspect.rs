use std::path::Path;

use super::receipt::Receipt;
use super::{InstalledSkill, Method, State};
use crate::{content_hash, directory_link, Error, Plugin, Result, Skill, SkillsFolder};

/// How `folder` stands against `plugin`: every skill the plugin has, then
/// those left over from an earlier version of it. Changes nothing.
pub fn inspect(plugin: &Plugin, folder: &SkillsFolder) -> Result<Vec<InstalledSkill>> {
    let mut found = Vec::new();
    for skill in &plugin.skills {
        let path = folder.path().join(&skill.name);
        let (state, method) = state_of(plugin, skill, &path)?;
        found.push(InstalledSkill {
            name: skill.name.clone(),
            path,
            state,
            method,
        });
    }
    found.extend(leftovers(plugin, folder)?);
    Ok(found)
}

fn state_of(plugin: &Plugin, skill: &Skill, path: &Path) -> Result<(State, Option<Method>)> {
    if directory_link::is_link(path) {
        let ours = directory_link::target(path)
            .is_some_and(|target| directory_link::same_path(&target, &skill.path));
        return Ok(if ours {
            (State::Current, Some(Method::Link))
        } else {
            (elsewhere(plugin, skill, path), None)
        });
    }
    if !path.exists() {
        return Ok((State::Missing, None));
    }
    let Some(receipt) = Receipt::read(path).filter(|receipt| receipt.plugin == plugin.name) else {
        return Ok((elsewhere(plugin, skill, path), None));
    };
    let source = content_hash::of_folder(&skill.path, &[])?;
    let installed = content_hash::of_folder(path, &[Receipt::FILE])?;
    let state = if installed == source && receipt.hash == source {
        State::Current
    } else if installed == receipt.hash || installed == source {
        // The second case is an edit the source has since caught up with:
        // nothing of the user's is lost by replacing it.
        State::Outdated
    } else {
        State::Edited
    };
    Ok((state, Some(Method::Copy)))
}

/// What a skill is that this plugin did not place. One that cannot be read is
/// no reason to fail: it is someone else's.
fn elsewhere(plugin: &Plugin, skill: &Skill, path: &Path) -> State {
    if content_hash::same_content(&skill.path, path, &[Receipt::FILE]).unwrap_or(false) {
        return State::Provided;
    }
    // A link leads to the plugin it is from: `<plugin>/skills/<skill>`.
    let other = directory_link::target(path)
        .and_then(|target| Plugin::read(target.parent()?.parent()?).ok())
        .filter(|other| other.name == plugin.name);
    match other {
        Some(other) => State::OtherVersion {
            version: other.version,
        },
        None => State::Foreign,
    }
}

/// What this plugin placed under names it no longer has.
fn leftovers(plugin: &Plugin, folder: &SkillsFolder) -> Result<Vec<InstalledSkill>> {
    let mut found = Vec::new();
    if !folder.path().is_dir() {
        return Ok(found);
    }
    let entries = std::fs::read_dir(folder.path()).map_err(Error::io(folder.path(), "listing"))?;
    for entry in entries {
        let path = entry.map_err(Error::io(folder.path(), "listing"))?.path();
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if plugin.skills.iter().any(|skill| skill.name == name) {
            continue;
        }
        let Some((method, edited)) = placed_by(plugin, &path)? else {
            continue;
        };
        let renamed_to = plugin
            .skills
            .iter()
            .find(|skill| skill.previous_names.contains(&name));
        let state = match renamed_to {
            _ if edited => State::Edited,
            Some(skill) => State::Renamed {
                to: skill.name.clone(),
            },
            None => State::Withdrawn,
        };
        found.push(InstalledSkill {
            name,
            path,
            state,
            method: Some(method),
        });
    }
    found.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(found)
}

/// How `plugin` placed what is at `path` and whether it was edited since, or
/// `None` when it did not place it.
fn placed_by(plugin: &Plugin, path: &Path) -> Result<Option<(Method, bool)>> {
    if directory_link::is_link(path) {
        // Ours when it points into the folder the plugin keeps its skills in.
        let target = directory_link::target(path);
        let parent = target.as_deref().and_then(Path::parent);
        let ours = parent
            .zip(plugin.skills_path.as_deref())
            .is_some_and(|(parent, skills)| directory_link::same_path(parent, skills));
        return Ok(ours.then_some((Method::Link, false)));
    }
    let Some(receipt) = Receipt::read(path).filter(|receipt| receipt.plugin == plugin.name) else {
        return Ok(None);
    };
    let installed = content_hash::of_folder(path, &[Receipt::FILE])?;
    Ok(Some((Method::Copy, installed != receipt.hash)))
}
