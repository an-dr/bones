use std::path::{Path, PathBuf};

use super::config::{entry, Config};
use super::ledger::Ledger;
use super::InstalledServer;
use crate::{Action, Change, Plugin, Result, State, Tool};

/// How `tool` stands against the MCP servers of `plugin`, then those left
/// over from an earlier version of it. `home` is the user's home folder.
/// Changes nothing.
pub fn inspect_servers(plugin: &Plugin, tool: Tool, home: &Path) -> Result<Vec<InstalledServer>> {
    let Some(path) = Config::path(tool, home) else {
        return Ok(unsupported(plugin));
    };
    let ledger = Ledger::read(&ledger_folder(tool, home))?;
    Ok(states(plugin, tool, &Config::read(path)?, &ledger))
}

/// Makes the MCP servers in the configuration of `tool` match `plugin`, as
/// [`install`](crate::install) does for skills.
///
/// The tool may rewrite the same file while it runs; register servers while
/// it does not.
pub fn register_servers(
    plugin: &Plugin,
    tool: Tool,
    home: &Path,
    overwrite_edited: bool,
) -> Result<Vec<Change>> {
    change(plugin, tool, home, overwrite_edited, true)
}

/// Removes the MCP servers registered for `plugin`. Entries the user edited
/// go only with `remove_edited`.
pub fn unregister_servers(
    plugin: &Plugin,
    tool: Tool,
    home: &Path,
    remove_edited: bool,
) -> Result<Vec<Change>> {
    change(plugin, tool, home, remove_edited, false)
}

fn change(
    plugin: &Plugin,
    tool: Tool,
    home: &Path,
    overwrite_edited: bool,
    register: bool,
) -> Result<Vec<Change>> {
    let Some(path) = Config::path(tool, home) else {
        return Ok(unsupported(plugin)
            .into_iter()
            .map(|server| Change {
                name: server.name,
                action: Action::Unsupported,
            })
            .collect());
    };
    let mut ledger = Ledger::read(&ledger_folder(tool, home))?;
    let mut config = Config::read(path)?;
    let mut changes = Vec::new();
    for found in states(plugin, tool, &config, &ledger) {
        let wanted = plugin
            .servers
            .iter()
            .find(|server| register && server.name == found.name)
            .and_then(|server| entry(tool, server));
        let action = match (&found.state, &wanted) {
            (State::Foreign, _) => Action::KeptForeign,
            (State::Unsupported, _) => Action::Unsupported,
            (State::Edited, _) if !overwrite_edited => Action::KeptEdited,
            (State::Current, Some(_)) | (State::Missing, None) => Action::Unchanged,
            (State::Missing, Some(_)) => Action::Installed,
            (_, Some(_)) => Action::Updated,
            (_, None) => Action::Removed,
        };
        if action.wrote() {
            config.set(&found.name, wanted.as_ref());
            ledger.set(&plugin.name, &found.name, wanted.as_ref());
        }
        changes.push(Change {
            name: found.name,
            action,
        });
    }
    if changes.iter().any(|change| change.action.wrote()) {
        // The configuration first: should the ledger fail, an entry of ours
        // counts as the user's and is kept, never the reverse.
        config.write()?;
        ledger.write()?;
    }
    Ok(changes)
}

fn states(plugin: &Plugin, tool: Tool, config: &Config, ledger: &Ledger) -> Vec<InstalledServer> {
    let mut found = Vec::new();
    for server in &plugin.servers {
        let installed = config.get(&server.name);
        let wanted = entry(tool, server);
        let unedited = installed
            .as_ref()
            .and_then(|entry| ledger.is_unedited(&plugin.name, &server.name, entry));
        let state = match (&installed, &wanted, unedited) {
            (Some(_), _, None) => State::Foreign,
            (None, None, _) => State::Unsupported,
            (None, Some(_), _) => State::Missing,
            (Some(_), None, _) => State::Withdrawn,
            (Some(installed), Some(wanted), Some(unedited)) => {
                if unedited && installed == wanted {
                    State::Current
                } else if unedited || installed == wanted {
                    State::Outdated
                } else {
                    State::Edited
                }
            }
        };
        found.push(InstalledServer {
            name: server.name.clone(),
            state,
        });
    }
    for name in ledger.names(&plugin.name) {
        if plugin.servers.iter().any(|server| server.name == name) {
            continue;
        }
        // Gone from the configuration too: the user removed it.
        let Some(installed) = config.get(&name) else {
            continue;
        };
        let state = match ledger.is_unedited(&plugin.name, &name, &installed) {
            Some(true) => State::Withdrawn,
            _ => State::Edited,
        };
        found.push(InstalledServer { name, state });
    }
    found
}

fn unsupported(plugin: &Plugin) -> Vec<InstalledServer> {
    plugin
        .servers
        .iter()
        .map(|server| InstalledServer {
            name: server.name.clone(),
            state: State::Unsupported,
        })
        .collect()
}

/// The tool's own folder, so that removing the tool removes the ledger.
fn ledger_folder(tool: Tool, home: &Path) -> PathBuf {
    let skills = tool.skills_path(home);
    skills.parent().unwrap_or(home).to_path_buf()
}
