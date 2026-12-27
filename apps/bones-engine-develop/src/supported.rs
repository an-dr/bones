//! Which engine releases this `bones-develop` works with (ADR-067).
//!
//! An older project keeps the tool of its own release: this one stops and
//! names the repository instead of guessing at crate names it does not know.

use semver::Version;

use crate::Result;

/// The oldest engine major version this tool works with.
const OLDEST_MAJOR: u64 = 7;

/// The bones repository URL shown when refusing an older engine.
pub const REPOSITORY_URL: &str = "https://github.com/an-dr/bones";

/// Fails when `spec` names an engine version (e.g. `7.0.0`, `=7.0.0-pre.1`,
/// or a legacy `v6.3.0` tag) that is older than [`OLDEST_MAJOR`].
pub fn check_spec(spec: &str) -> Result {
    parse_version(spec).map_or(Ok(()), |version| check(&version))
}

/// Fails for an engine version this tool does not work with.
pub fn check(version: &Version) -> Result {
    if version.major >= OLDEST_MAJOR {
        return Ok(());
    }
    Err(too_old(&format!("bones {version}")))
}

/// The error for `engine`, a description of an engine that is too old.
pub fn too_old(engine: &str) -> String {
    format!(
        "{engine} is older than {OLDEST_MAJOR}.0, the oldest engine bones-develop {} works with; its own tools and manual are in {REPOSITORY_URL}",
        crate::versions::TOOL,
    )
}

/// Parses a Cargo version pin or legacy `v*` tag into a [`Version`].
pub fn parse_version(spec: &str) -> Option<Version> {
    let trimmed = spec.trim().trim_start_matches(['=', '^', '~', 'v']);
    if let Ok(version) = Version::parse(trimmed) {
        return Some(version);
    }
    // Support short Cargo requirements such as `"7"` or `"7.1"`.
    let mut parts = trimmed.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next().map_or(Ok(0), str::parse).ok()?;
    let patch: u64 = parts.next().map_or(Ok(0), str::parse).ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(Version::new(major, minor, patch))
}

#[cfg(test)]
mod tests;
