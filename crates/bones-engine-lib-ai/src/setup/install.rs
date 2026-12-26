use std::path::Path;

use super::receipt::Receipt;
use super::{inspect, Action, Change, InstalledSkill, Method, Options, State};
use crate::{content_hash, directory_link, Error, Plugin, Result, Skill, SkillsFolder};

/// Makes `folder` match `plugin`: adds what is missing, updates what is
/// outdated, and removes what the plugin renamed or withdrew. Running it again
/// changes nothing.
///
/// A failure never leaves a half-written skill; install again to continue.
pub fn install(plugin: &Plugin, folder: &SkillsFolder, options: Options) -> Result<Vec<Change>> {
    if folder.is_in_workspace() && options.method == Method::Link {
        return Err(Error::new(
            folder.path(),
            "a workspace holds copies only; a link would point outside it",
        ));
    }
    folder.check()?;
    let installed = inspect(plugin, folder)?;
    std::fs::create_dir_all(folder.path()).map_err(Error::io(folder.path(), "creating"))?;

    let mut changes = Vec::new();
    for found in installed {
        let source = plugin.skills.iter().find(|skill| skill.name == found.name);
        let action = match source {
            Some(skill) => place(plugin, skill, &found, options)?,
            None => take_out(&found, options.overwrite_edited)?,
        };
        changes.push(Change {
            name: found.name,
            action,
        });
    }
    Ok(changes)
}

/// Removes everything `plugin` placed in `folder`, under its present or
/// earlier names. Copies the user edited go only with `remove_edited`.
pub fn uninstall(
    plugin: &Plugin,
    folder: &SkillsFolder,
    remove_edited: bool,
) -> Result<Vec<Change>> {
    folder.check()?;
    inspect(plugin, folder)?
        .into_iter()
        .map(|found| {
            let action = take_out(&found, remove_edited)?;
            Ok(Change {
                name: found.name,
                action,
            })
        })
        .collect()
}

fn place(
    plugin: &Plugin,
    skill: &Skill,
    found: &InstalledSkill,
    options: Options,
) -> Result<Action> {
    let action = match found.state {
        State::Provided => return Ok(Action::Unchanged),
        State::OtherVersion { .. } | State::Foreign => return Ok(Action::KeptForeign),
        State::Unsupported => return Ok(Action::Unsupported),
        State::Edited if !options.overwrite_edited => return Ok(Action::KeptEdited),
        State::Current if found.method == Some(options.method) => return Ok(Action::Unchanged),
        State::Missing => Action::Installed,
        _ => Action::Updated,
    };
    match options.method {
        Method::Copy => copy(plugin, skill, found)?,
        Method::Link => {
            remove(found)?;
            directory_link::create(&skill.path, &found.path)
                .map_err(Error::io(&found.path, "linking"))?;
        }
    }
    Ok(action)
}

fn take_out(found: &InstalledSkill, remove_edited: bool) -> Result<Action> {
    match found.state {
        State::Missing => Ok(Action::Unchanged),
        State::Provided | State::OtherVersion { .. } | State::Foreign => Ok(Action::KeptForeign),
        State::Unsupported => Ok(Action::Unsupported),
        State::Edited if !remove_edited => Ok(Action::KeptEdited),
        _ => remove(found).map(|()| Action::Removed),
    }
}

/// Copies beside the destination first, so a failed copy leaves the installed
/// skill as it was.
fn copy(plugin: &Plugin, skill: &Skill, found: &InstalledSkill) -> Result<()> {
    let staging = found
        .path
        .with_file_name(format!(".{}.bones-ai-new", skill.name));
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(Error::io(&staging, "removing"))?;
    }
    let placed = fill(plugin, skill, &staging).and_then(|()| {
        remove(found)?;
        std::fs::rename(&staging, &found.path).map_err(Error::io(&found.path, "placing"))
    });
    if placed.is_err() {
        // The first error is the one worth reporting.
        let _ = std::fs::remove_dir_all(&staging);
    }
    placed
}

/// Writes a copy of `skill` and its receipt into the new folder `to`.
fn fill(plugin: &Plugin, skill: &Skill, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).map_err(Error::io(to, "creating"))?;
    for file in content_hash::files(&skill.path)? {
        let (source, destination) = (skill.path.join(&file), to.join(&file));
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(Error::io(parent, "creating"))?;
        }
        std::fs::copy(&source, &destination).map_err(Error::io(&source, "copying"))?;
    }
    Receipt {
        format: Receipt::FORMAT,
        plugin: plugin.name.clone(),
        version: plugin.version.clone(),
        skill: skill.name.clone(),
        source: skill.path.display().to_string(),
        // Of the copy, not the source, which may have changed meanwhile.
        hash: content_hash::of_folder(to, &[])?,
    }
    .write(to)
}

/// Callers have established that what is there is ours.
fn remove(found: &InstalledSkill) -> Result<()> {
    match found.method {
        None => Ok(()),
        Some(Method::Link) => {
            directory_link::remove(&found.path).map_err(Error::io(&found.path, "removing"))
        }
        Some(Method::Copy) => {
            std::fs::remove_dir_all(&found.path).map_err(Error::io(&found.path, "removing"))
        }
    }
}
