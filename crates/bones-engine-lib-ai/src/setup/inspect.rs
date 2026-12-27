use std::path::{Path, PathBuf};

use super::receipt::Receipt;
use super::{InstalledSkill, Method, State};
use crate::host::{self, Host};
use crate::portable_path::{self, path_str};
use crate::{content_hash, directory_link, Error, Plugin, Result, Skill, SkillsFolder};

/// How `folder` stands against `plugin`: every skill the plugin has, then
/// those left over from an earlier version of it. Changes nothing.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn inspect(plugin: &Plugin, folder: &SkillsFolder) -> Result<Vec<InstalledSkill>> {
    inspect_with(&crate::NativeHost, plugin, folder)
}

/// [`inspect`] using an explicit [`Host`].
pub fn inspect_with(
    host: &dyn Host,
    plugin: &Plugin,
    folder: &SkillsFolder,
) -> Result<Vec<InstalledSkill>> {
    let style = host.path_style();
    let folder_str = path_str(folder.path());
    let mut found = Vec::new();
    for skill in &plugin.skills {
        let path = PathBuf::from(portable_path::join(&folder_str, &skill.name, style));
        let (state, method) = state_of(host, plugin, skill, &path)?;
        found.push(InstalledSkill {
            name: skill.name.clone(),
            path,
            state,
            method,
        });
    }
    found.extend(leftovers(host, plugin, folder)?);
    Ok(found)
}

fn state_of(
    host: &dyn Host,
    plugin: &Plugin,
    skill: &Skill,
    path: &Path,
) -> Result<(State, Option<Method>)> {
    if directory_link::is_link(host, path) {
        let ours = directory_link::target(host, path)
            .is_some_and(|target| directory_link::same_path(host, &target, &skill.path));
        return Ok(if ours {
            (State::Current, Some(Method::Link))
        } else {
            (elsewhere(host, plugin, skill, path), None)
        });
    }
    if !host::exists(host, &path_str(path)) {
        return Ok((State::Missing, None));
    }
    let Some(receipt) = Receipt::read(host, path).filter(|receipt| receipt.plugin == plugin.name)
    else {
        return Ok((elsewhere(host, plugin, skill, path), None));
    };
    let source = content_hash::of_folder(host, &skill.path, &[])?;
    let installed = content_hash::of_folder(host, path, &[Receipt::FILE])?;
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
fn elsewhere(host: &dyn Host, plugin: &Plugin, skill: &Skill, path: &Path) -> State {
    if content_hash::same_content(host, &skill.path, path, &[Receipt::FILE]).unwrap_or(false) {
        return State::Provided;
    }
    // A link leads to the plugin it is from: `<plugin>/skills/<skill>`.
    let style = host.path_style();
    let other = directory_link::target(host, path)
        .and_then(|target| {
            let skills_dir = portable_path::parent(&path_str(&target), style)?;
            let plugin_dir = portable_path::parent(&skills_dir, style)?;
            Plugin::read_with(host, Path::new(&plugin_dir)).ok()
        })
        .filter(|other| other.name == plugin.name);
    match other {
        Some(other) => State::OtherVersion {
            version: other.version,
        },
        None => State::Foreign,
    }
}

/// What this plugin placed under names it no longer has.
fn leftovers(
    host: &dyn Host,
    plugin: &Plugin,
    folder: &SkillsFolder,
) -> Result<Vec<InstalledSkill>> {
    let mut found = Vec::new();
    let folder_str = path_str(folder.path());
    if !host::is_dir(host, &folder_str) {
        return Ok(found);
    }
    let style = host.path_style();
    let entries = host
        .read_dir(&folder_str)
        .map_err(Error::host(folder.path(), "listing"))?;
    for entry in entries {
        let name = entry.name;
        if plugin.skills.iter().any(|skill| skill.name == name) {
            continue;
        }
        let path = PathBuf::from(portable_path::join(&folder_str, &name, style));
        let Some((method, edited)) = placed_by(host, plugin, &path)? else {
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
fn placed_by(host: &dyn Host, plugin: &Plugin, path: &Path) -> Result<Option<(Method, bool)>> {
    if directory_link::is_link(host, path) {
        // Ours when it points into the folder the plugin keeps its skills in.
        let target = directory_link::target(host, path);
        let parent = target
            .as_deref()
            .and_then(|t| portable_path::parent(&path_str(t), host.path_style()))
            .map(PathBuf::from);
        let ours = parent
            .as_deref()
            .zip(plugin.skills_path.as_deref())
            .is_some_and(|(parent, skills)| directory_link::same_path(host, parent, skills));
        return Ok(ours.then_some((Method::Link, false)));
    }
    let Some(receipt) = Receipt::read(host, path).filter(|receipt| receipt.plugin == plugin.name)
    else {
        return Ok(None);
    };
    let installed = content_hash::of_folder(host, path, &[Receipt::FILE])?;
    Ok(Some((Method::Copy, installed != receipt.hash)))
}
