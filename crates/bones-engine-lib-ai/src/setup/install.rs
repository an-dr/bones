use std::path::{Path, PathBuf};

use super::inspect::inspect_with;
use super::receipt::Receipt;
use super::{Action, Change, InstalledSkill, Method, Options, State};
use crate::host::{self, Host};
use crate::portable_path::{self, path_str};
use crate::{content_hash, directory_link, Error, Plugin, Result, Skill, SkillsFolder};

/// Makes `folder` match `plugin`: adds what is missing, updates what is
/// outdated, and removes what the plugin renamed or withdrew. Running it again
/// changes nothing.
///
/// A failure never leaves a half-written skill; install again to continue.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn install(plugin: &Plugin, folder: &SkillsFolder, options: Options) -> Result<Vec<Change>> {
    install_with(&crate::NativeHost, plugin, folder, options)
}

/// [`install`] using an explicit [`Host`].
pub fn install_with(
    host: &dyn Host,
    plugin: &Plugin,
    folder: &SkillsFolder,
    options: Options,
) -> Result<Vec<Change>> {
    if folder.is_in_workspace() && options.method == Method::Link {
        return Err(Error::new(
            folder.path(),
            "a workspace holds copies only; a link would point outside it",
        ));
    }
    folder.check(host)?;
    let installed = inspect_with(host, plugin, folder)?;
    host.create_dir_all(&path_str(folder.path()))
        .map_err(Error::host(folder.path(), "creating"))?;

    let mut changes = Vec::new();
    for found in installed {
        let source = plugin.skills.iter().find(|skill| skill.name == found.name);
        let action = match source {
            Some(skill) => place(host, plugin, skill, &found, options)?,
            None => take_out(host, &found, options.overwrite_edited)?,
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
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn uninstall(
    plugin: &Plugin,
    folder: &SkillsFolder,
    remove_edited: bool,
) -> Result<Vec<Change>> {
    uninstall_with(&crate::NativeHost, plugin, folder, remove_edited)
}

/// [`uninstall`] using an explicit [`Host`].
pub fn uninstall_with(
    host: &dyn Host,
    plugin: &Plugin,
    folder: &SkillsFolder,
    remove_edited: bool,
) -> Result<Vec<Change>> {
    folder.check(host)?;
    inspect_with(host, plugin, folder)?
        .into_iter()
        .map(|found| {
            let action = take_out(host, &found, remove_edited)?;
            Ok(Change {
                name: found.name,
                action,
            })
        })
        .collect()
}

fn place(
    host: &dyn Host,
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
        Method::Copy => copy(host, plugin, skill, found)?,
        Method::Link => link(host, skill, found)?,
    }
    Ok(action)
}

/// Creates the link beside the destination first, so a failed or unsupported
/// link leaves any existing installed skill untouched.
fn link(host: &dyn Host, skill: &Skill, found: &InstalledSkill) -> Result<()> {
    let found_str = path_str(&found.path);
    let staging_str = portable_path::with_file_name(
        &found_str,
        &format!(".{}.bones-ai-new", skill.name),
        host.path_style(),
    );
    let staging = PathBuf::from(&staging_str);
    if host::symlink_exists(host, &staging_str) {
        let _ = directory_link::remove(host, &staging);
        let _ = host.remove_dir_all(&staging_str);
    }
    directory_link::create(host, &skill.path, &staging)
        .map_err(Error::host(&found.path, "linking"))?;
    let placed = remove(host, found).and_then(|()| {
        host.rename(&staging_str, &found_str)
            .map_err(Error::host(&found.path, "placing"))
    });
    if placed.is_err() {
        let _ = directory_link::remove(host, &staging);
    }
    placed
}

fn take_out(host: &dyn Host, found: &InstalledSkill, remove_edited: bool) -> Result<Action> {
    match found.state {
        State::Missing => Ok(Action::Unchanged),
        State::Provided | State::OtherVersion { .. } | State::Foreign => Ok(Action::KeptForeign),
        State::Unsupported => Ok(Action::Unsupported),
        State::Edited if !remove_edited => Ok(Action::KeptEdited),
        _ => remove(host, found).map(|()| Action::Removed),
    }
}

/// Copies beside the destination first, so a failed copy leaves the installed
/// skill as it was.
fn copy(host: &dyn Host, plugin: &Plugin, skill: &Skill, found: &InstalledSkill) -> Result<()> {
    let found_str = path_str(&found.path);
    let staging_str = portable_path::with_file_name(
        &found_str,
        &format!(".{}.bones-ai-new", skill.name),
        host.path_style(),
    );
    let staging = PathBuf::from(&staging_str);
    if host::exists(host, &staging_str) {
        host.remove_dir_all(&staging_str)
            .map_err(Error::host(&staging, "removing"))?;
    }
    let placed = fill(host, plugin, skill, &staging).and_then(|()| {
        remove(host, found)?;
        host.rename(&staging_str, &found_str)
            .map_err(Error::host(&found.path, "placing"))
    });
    if placed.is_err() {
        // The first error is the one worth reporting.
        let _ = host.remove_dir_all(&staging_str);
    }
    placed
}

/// Writes a copy of `skill` and its receipt into the new folder `to`.
fn fill(host: &dyn Host, plugin: &Plugin, skill: &Skill, to: &Path) -> Result<()> {
    let style = host.path_style();
    let to_str = path_str(to);
    let skill_str = path_str(&skill.path);
    host.create_dir_all(&to_str)
        .map_err(Error::host(to, "creating"))?;
    for file in content_hash::files(host, &skill.path)? {
        let source_str = portable_path::join(&skill_str, &file, style);
        let dest_str = portable_path::join(&to_str, &file, style);
        if let Some(parent) = portable_path::parent(&dest_str, style) {
            host.create_dir_all(&parent)
                .map_err(Error::host(Path::new(&parent), "creating"))?;
        }
        let bytes = host
            .read_bytes(&source_str)
            .map_err(Error::host(Path::new(&source_str), "copying"))?;
        host.write_bytes(&dest_str, &bytes)
            .map_err(Error::host(Path::new(&dest_str), "copying"))?;
        host.copy_permissions(&source_str, &dest_str)
            .map_err(Error::host(Path::new(&dest_str), "copying"))?;
    }
    Receipt {
        format: Receipt::FORMAT,
        plugin: plugin.name.clone(),
        version: plugin.version.clone(),
        skill: skill.name.clone(),
        source: skill_str,
        // Of the copy, not the source, which may have changed meanwhile.
        hash: content_hash::of_folder(host, to, &[])?,
    }
    .write(host, to)
}

/// Callers have established that what is there is ours.
fn remove(host: &dyn Host, found: &InstalledSkill) -> Result<()> {
    match found.method {
        None => Ok(()),
        Some(Method::Link) => {
            directory_link::remove(host, &found.path).map_err(Error::host(&found.path, "removing"))
        }
        Some(Method::Copy) => host
            .remove_dir_all(&path_str(&found.path))
            .map_err(Error::host(&found.path, "removing")),
    }
}
