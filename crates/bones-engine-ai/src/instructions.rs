//! A plugin's instructions in the file a tool loads at every start.

use std::path::Path;

use crate::{
    inspect, remove_section, set_section, Action, Lifetime, Plugin, Result, Section, SkillsFolder,
    Tool,
};

/// Places the instructions of `plugin` for `tool`, or takes out those of an
/// earlier version. They speak of the skills, so without one in place, whoever
/// placed it, they stay out.
pub fn place_instructions(plugin: &Plugin, tool: Tool, home: &Path) -> Result<Action> {
    let installed = inspect(plugin, &SkillsFolder::of_tool_in(tool, home))?;
    let usable = installed.iter().any(|skill| skill.state.is_there());
    match &plugin.instructions {
        Some(text) if usable => set_section(
            &tool.instructions_path(home),
            &Section {
                id: section_id(plugin),
                lifetime: Lifetime::Permanent,
                text: text.clone(),
            },
        ),
        _ => remove_instructions(plugin, tool, home),
    }
}

pub fn remove_instructions(plugin: &Plugin, tool: Tool, home: &Path) -> Result<Action> {
    remove_section(&tool.instructions_path(home), &section_id(plugin))
}

/// The plugin's section, in a tool's file and in a workspace's.
pub fn section_id(plugin: &Plugin) -> String {
    // A plugin name may hold dots, an id may not.
    format!("skills-{}", plugin.name.replace('.', "-"))
}
