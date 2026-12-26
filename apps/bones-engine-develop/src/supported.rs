//! Which engine releases this `bones-develop` works with (ADR-067).
//!
//! An older project keeps the tool of its own release: this one stops and
//! names the repository instead of guessing at crate names it does not know.

use semver::Version;

use crate::{repository, Result};

/// The oldest engine major version this tool works with.
const OLDEST_MAJOR: u64 = 7;

/// Fails when `tag` names an engine release that is too old. Any other tag or
/// branch passes; the version in its source decides (`Source::check_supported`).
pub fn check_tag(tag: &str) -> Result {
    engine_version(tag).map_or(Ok(()), |version| check(&version))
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
        "{engine} is older than {OLDEST_MAJOR}.0, the oldest engine bones-develop {} works with; its own tools and manual are in {}",
        crate::versions::TOOL,
        repository::url()
    )
}

/// The newest supported release among `tags`. A pre-release counts only while
/// no supported release exists.
pub fn newest(tags: &[String]) -> Option<&String> {
    let version = |tag: &&String| engine_version(tag);
    let supported = || {
        tags.iter()
            .filter(|tag| version(tag).is_some_and(|version| check(&version).is_ok()))
    };
    supported()
        .filter(|tag| version(tag).is_some_and(|version| version.pre.is_empty()))
        .max_by_key(version)
        .or_else(|| supported().max_by_key(version))
}

/// The version a `v*` tag names, or `None` for any other tag or branch.
fn engine_version(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v')?).ok()
}

#[cfg(test)]
mod tests;
