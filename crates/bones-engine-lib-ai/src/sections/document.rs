use std::path::Path;

use super::{FoundSection, Lifetime, Section};
use crate::host::Host;
use crate::plugin::is_skill_name;
use crate::portable_path::path_str;
use crate::{edit, Action, Error, Result};

pub(super) const BEGIN: &str = "<!-- ai-section:begin id=";
pub(super) const END: &str = "<!-- ai-section:end id=";
const MARKER: &str = "<!-- ai-section:";

/// The sections in the file at `path`, in order; none when it does not exist.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn read_sections(path: &Path) -> Result<Vec<FoundSection>> {
    read_sections_with(&crate::NativeHost, path)
}

/// [`read_sections`] using an explicit [`Host`].
pub fn read_sections_with(host: &dyn Host, path: &Path) -> Result<Vec<FoundSection>> {
    find(path, &edit::read(host, path)?.unwrap_or_default())
}

/// Puts `section` in the file: in place of the one with its id, or else at
/// the end. Creates the file when there is none. The rest keeps its bytes.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn set_section(path: &Path, section: &Section) -> Result<Action> {
    set_section_with(&crate::NativeHost, path, section)
}

/// [`set_section`] using an explicit [`Host`].
pub fn set_section_with(host: &dyn Host, path: &Path, section: &Section) -> Result<Action> {
    if !is_skill_name(&section.id) {
        return Err(Error::new(
            path,
            format!(
                "the section id '{}' is invalid; use lowercase letters, digits, and single hyphens",
                section.id
            ),
        ));
    }
    if section.text.contains(MARKER) {
        return Err(Error::new(path, "a section cannot hold a section marker"));
    }
    let mut text = edit::read(host, path)?.unwrap_or_default();
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let rendered = section.render().replace('\n', newline);
    let found = find(path, &text)?
        .into_iter()
        .find(|found| found.id == section.id);
    let action = match found {
        Some(found) if text[found.range.clone()] == rendered => return Ok(Action::Unchanged),
        Some(found) => {
            text.replace_range(found.range, &rendered);
            Action::Updated
        }
        None => {
            if !text.is_empty() {
                if !text.ends_with('\n') {
                    text.push_str(newline);
                }
                // The one blank line that removing takes away again.
                text.push_str(newline);
            }
            text.push_str(&rendered);
            Action::Installed
        }
    };
    edit::write(host, path, &text)?;
    Ok(action)
}

/// Takes the section `id` out of the file, and deletes the file when nothing
/// else is in it.
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub fn remove_section(path: &Path, id: &str) -> Result<Action> {
    remove_section_with(&crate::NativeHost, path, id)
}

/// [`remove_section`] using an explicit [`Host`].
pub fn remove_section_with(host: &dyn Host, path: &Path, id: &str) -> Result<Action> {
    let Some(mut text) = edit::read(host, path)? else {
        return Ok(Action::Unchanged);
    };
    let Some(found) = find(path, &text)?.into_iter().find(|found| found.id == id) else {
        return Ok(Action::Unchanged);
    };
    let mut start = found.range.start;
    for blank in ["\n\r\n", "\n\n"] {
        if text[..start].ends_with(blank) {
            start -= blank.len() - 1;
            break;
        }
    }
    text.replace_range(start..found.range.end, "");
    if text.trim().is_empty() {
        host.remove_file(&path_str(path))
            .map_err(Error::host(path, "removing"))?;
    } else {
        edit::write(host, path, &text)?;
    }
    Ok(Action::Removed)
}

/// Refuses a file whose markers do not pair up: a guess could delete what the
/// user wrote between them.
fn find(path: &Path, text: &str) -> Result<Vec<FoundSection>> {
    let mut found: Vec<FoundSection> = Vec::new();
    let mut open: Option<(String, Lifetime, usize, usize)> = None;
    let mut offset = 0;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        let (start, number) = (offset, index + 1);
        offset += line.len();
        let problem = |what: &str| {
            Error::new(
                path,
                format!("line {number}: {what}; repair or delete the marker by hand"),
            )
        };
        let content = line.trim_end();
        if let Some(rest) = content.strip_prefix(BEGIN) {
            if open.is_some() {
                return Err(problem("a section begins inside another"));
            }
            let parsed = rest.strip_suffix(" -->").and_then(|rest| {
                let (id, word) = rest.split_once(" mode=")?;
                let lifetime = Lifetime::ALL.into_iter().find(|mode| mode.word() == word)?;
                Some((id.to_string(), lifetime))
            });
            let Some((id, lifetime)) = parsed else {
                return Err(problem("the begin marker cannot be read"));
            };
            if found.iter().any(|section| section.id == id) {
                return Err(problem("a second section has the same id"));
            }
            open = Some((id, lifetime, start, number));
        } else if let Some(rest) = content.strip_prefix(END) {
            let ends = rest.strip_suffix(" -->");
            match open.take() {
                Some((id, lifetime, start, line)) if ends == Some(&id) => {
                    found.push(FoundSection {
                        id,
                        lifetime,
                        line,
                        range: start..offset,
                    });
                }
                _ => return Err(problem("an end marker matches no begin marker")),
            }
        }
    }
    match open {
        Some((id, _, _, line)) => Err(Error::new(
            path,
            format!("line {line}: the section '{id}' has no end marker; add it or delete the begin marker by hand"),
        )),
        None => Ok(found),
    }
}
