//! A plugin in one workspace: its skills, and the section in `AGENTS.md`
//! that tells an agent they are there.

use std::path::{Path, PathBuf};

use crate::host::Host;
use crate::portable_path::{self, path_str};
use crate::{
    directory_link, inspect_with, install_with, instructions::section_id, remove_section_with,
    set_section_with, uninstall_with, Change, Error, Lifetime, Options, Plugin, Result, Section,
    SkillsFolder,
};

/// Copies the skills of `plugin` into `.ai/skills` of the workspace at
/// `root` and lists them in its `AGENTS.md`. Nothing outside `root` changes.
/// The plugin's MCP servers are left out: each tool reads those from a place
/// of its own.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn install_in_workspace(
    plugin: &Plugin,
    root: &Path,
    overwrite_edited: bool,
) -> Result<Vec<Change>> {
    install_in_workspace_with(&crate::NativeHost, plugin, root, overwrite_edited)
}

/// [`install_in_workspace`] using an explicit [`Host`].
pub fn install_in_workspace_with(
    host: &dyn Host,
    plugin: &Plugin,
    root: &Path,
    overwrite_edited: bool,
) -> Result<Vec<Change>> {
    let folder = SkillsFolder::of_workspace_with(host, root)?;
    let agents = agents_file(host, root)?;
    let options = Options {
        overwrite_edited,
        ..Options::default()
    };
    let changes = install_with(host, plugin, &folder, options)?;
    let listed: Vec<String> = plugin
        .skills
        .iter()
        .zip(inspect_with(host, plugin, &folder)?)
        .filter(|(_, installed)| installed.state.is_there())
        .map(|(skill, _)| {
            format!(
                "- [{0}](.ai/skills/{0}/SKILL.md): {1}",
                skill.name, skill.description
            )
        })
        .collect();
    let id = section_id(plugin);
    if listed.is_empty() {
        remove_section_with(host, &agents, &id)?;
    } else {
        let instructions = match &plugin.instructions {
            Some(text) => format!("{text}\n\n"),
            None => String::new(),
        };
        let section = Section {
            id,
            lifetime: Lifetime::Permanent,
            text: format!(
                "## Skills from {}\n\n{instructions}Read a skill's file before a task it describes.\n\n{}",
                plugin.name,
                listed.join("\n")
            ),
        };
        set_section_with(host, &agents, &section)?;
    }
    Ok(changes)
}

/// Undoes [`install_in_workspace`]. A skill the user edited is kept unless
/// `remove_edited`, but no longer listed.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn uninstall_from_workspace(
    plugin: &Plugin,
    root: &Path,
    remove_edited: bool,
) -> Result<Vec<Change>> {
    uninstall_from_workspace_with(&crate::NativeHost, plugin, root, remove_edited)
}

/// [`uninstall_from_workspace`] using an explicit [`Host`].
pub fn uninstall_from_workspace_with(
    host: &dyn Host,
    plugin: &Plugin,
    root: &Path,
    remove_edited: bool,
) -> Result<Vec<Change>> {
    let folder = SkillsFolder::of_workspace_with(host, root)?;
    let agents = agents_file(host, root)?;
    let changes = uninstall_with(host, plugin, &folder, remove_edited)?;
    remove_section_with(host, &agents, &section_id(plugin))?;
    // Both fail, as they should, while something else is in them.
    let _ = host.remove_dir(&path_str(folder.path()));
    let ai_dir = portable_path::join(&path_str(root), ".ai", host.path_style());
    let _ = host.remove_dir(&ai_dir);
    Ok(changes)
}

/// `AGENTS.md` of the workspace, refused when it is a link out of it.
fn agents_file(host: &dyn Host, root: &Path) -> Result<PathBuf> {
    let root_str = path_str(root);
    let path_s = portable_path::join(&root_str, "AGENTS.md", host.path_style());
    let path = PathBuf::from(&path_s);
    if directory_link::is_link(host, &path) && !portable_path::is_inside(host, &root_str, &path_s) {
        return Err(Error::new(
            &path,
            "is a link out of the workspace; replace it with a file",
        ));
    }
    Ok(path)
}

#[cfg(test)]
mod tests;
