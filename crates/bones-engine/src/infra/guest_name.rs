//! Which names a guest may have. A name is the guest's address on the bus,
//! the key of its permissions, and the name of its saved state, so both hosts
//! check it before they load anything.

use crate::infra::bus::Registry;
use bones_engine_messages::catalogue;

/// Refuses a name a new guest may not load under. A reload keeps a name that
/// is already its own, so it is not checked again.
pub(crate) fn check(name: &str, registry: &Registry) -> Result<(), String> {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-');
    if name.is_empty() || !name.chars().all(plain) {
        return Err(format!(
            "'{name}' is no name for an extension; use only a to z, 0 to 9, _ and -"
        ));
    }
    if catalogue::is_engine_name(name) {
        return Err(format!(
            "the name '{name}' belongs to the engine; rename the extension"
        ));
    }
    if is_device_name(name) {
        return Err(format!(
            "the name '{name}' belongs to a device on Windows, so no state can be saved under it; rename the extension"
        ));
    }
    if registry.contains_ignoring_case(name) {
        return Err(format!(
            "the name '{name}' is in use by a module or another extension; rename the extension"
        ));
    }
    Ok(())
}

/// Whether Windows takes a file of this name for a device, whatever its case
/// and its extension: `con.bin` can be the console. Refused on every system,
/// so an application does not lose state only on Windows.
pub(crate) fn is_device_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let stem = stem.to_ascii_lowercase();
    if matches!(stem.as_str(), "con" | "prn" | "aux" | "nul") {
        return true;
    }
    let port = stem
        .strip_prefix("com")
        .or_else(|| stem.strip_prefix("lpt"));
    port.is_some_and(|port| {
        let mut chars = port.chars();
        matches!(
            chars.next(),
            Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}')
        ) && chars.next().is_none()
    })
}

#[cfg(test)]
mod tests;
