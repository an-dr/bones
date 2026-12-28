//! Which running application a command means: applications differ by their
//! devtools port alone, because devtools answers only on its own machine.

use std::path::{Path, PathBuf};

use crate::project::Project;
use crate::Result;

/// The variable naming the port, as the engine of a generated project reads it.
pub const VARIABLE: &str = "BONES_DEVTOOLS_PORT";
/// The port when nothing else names one.
const DEFAULT: u16 = 8642;

/// The port to use: the one typed, else the variable's, else the one the
/// project remembers, else 8642.
pub fn choose(typed: Option<u16>) -> u16 {
    let variable = std::env::var(VARIABLE).ok();
    let project = Project::locate().ok();
    let remembered = project.and_then(|project| remembered(&project.root));
    first(typed, variable.as_deref(), remembered)
}

fn first(typed: Option<u16>, variable: Option<&str>, remembered: Option<u16>) -> u16 {
    typed
        .or_else(|| variable.and_then(|text| parse(text).ok()))
        .or(remembered)
        .unwrap_or(DEFAULT)
}

/// The port `root`'s project remembers, if any.
fn remembered(root: &Path) -> Option<u16> {
    parse(&std::fs::read_to_string(file(root)).ok()?).ok()
}

/// Makes `port` the one that commands inside the project at `root` use.
pub fn remember(root: &Path, port: u16) -> Result {
    let file = file(root);
    std::fs::create_dir_all(file.parent().unwrap())
        .and_then(|()| std::fs::write(&file, format!("{port}\n")))
        .map_err(|error| format!("writing {}: {error}", file.display()))
}

fn file(root: &Path) -> PathBuf {
    root.join(".bones/devtools-port")
}

pub fn parse(text: &str) -> Result<u16> {
    let port = text.trim().parse().ok().filter(|port| *port > 0);
    port.ok_or_else(|| format!("'{text}' is not a port number"))
}

#[cfg(test)]
mod tests;
