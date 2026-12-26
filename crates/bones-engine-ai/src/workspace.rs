//! A plugin in one workspace: its skills, and the section in `AGENTS.md`
//! that tells an agent they are there.

use std::path::{Path, PathBuf};

use crate::{
    directory_link, inspect, install, instructions::section_id, remove_section, set_section,
    uninstall, Change, Error, Lifetime, Options, Plugin, Result, Section, SkillsFolder,
};

/// Copies the skills of `plugin` into `.ai/skills` of the workspace at
/// `root` and lists them in its `AGENTS.md`. Nothing outside `root` changes.
/// The plugin's MCP servers are left out: each tool reads those from a place
/// of its own.
pub fn install_in_workspace(
    plugin: &Plugin,
    root: &Path,
    overwrite_edited: bool,
) -> Result<Vec<Change>> {
    let folder = SkillsFolder::of_workspace(root)?;
    let agents = agents_file(root)?;
    let options = Options {
        overwrite_edited,
        ..Options::default()
    };
    let changes = install(plugin, &folder, options)?;
    let listed: Vec<String> = plugin
        .skills
        .iter()
        .zip(inspect(plugin, &folder)?)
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
        remove_section(&agents, &id)?;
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
        set_section(&agents, &section)?;
    }
    Ok(changes)
}

/// Undoes [`install_in_workspace`]. A skill the user edited is kept unless
/// `remove_edited`, but no longer listed.
pub fn uninstall_from_workspace(
    plugin: &Plugin,
    root: &Path,
    remove_edited: bool,
) -> Result<Vec<Change>> {
    let folder = SkillsFolder::of_workspace(root)?;
    let agents = agents_file(root)?;
    let changes = uninstall(plugin, &folder, remove_edited)?;
    remove_section(&agents, &section_id(plugin))?;
    // Both fail, as they should, while something else is in them.
    let _ = std::fs::remove_dir(folder.path());
    let _ = std::fs::remove_dir(root.join(".ai"));
    Ok(changes)
}

/// `AGENTS.md` of the workspace, refused when it is a link out of it.
fn agents_file(root: &Path) -> Result<PathBuf> {
    let path = root.join("AGENTS.md");
    if directory_link::is_link(&path) {
        let inside = std::fs::canonicalize(root)
            .ok()
            .zip(std::fs::canonicalize(&path).ok())
            .is_some_and(|(root, file)| file.starts_with(root));
        if !inside {
            return Err(Error::new(
                &path,
                "is a link out of the workspace; replace it with a file",
            ));
        }
    }
    Ok(path)
}

#[cfg(test)]
mod tests;
