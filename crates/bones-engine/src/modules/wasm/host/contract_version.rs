//! Refuses a component built for a contract this host does not have
//! (ADR-085), with the reason and the fix in the error.
//!
//! wasmtime refuses it as well, but its error names a missing import and says
//! neither which version the application has nor what to do.

use wasmtime::component::Component;
use wasmtime::Engine;

/// What every interface of the contract is named with, before its version.
const PACKAGE: &str = "bones:extension/";

/// The version of the contract this host implements.
pub(super) fn host_version() -> &'static str {
    include_str!("../wit/extension.wit")
        .lines()
        .find_map(|line| line.trim().strip_prefix("package bones:extension@"))
        .map_or("", |rest| rest.trim_end_matches(';'))
}

/// Fails when `component` was built for a version that does not fit.
pub(super) fn check(engine: &Engine, component: &Component) -> wasmtime::Result<()> {
    let ty = component.component_type();
    let built_for = ty
        .imports(engine)
        .map(|(name, _)| name)
        .chain(ty.exports(engine).map(|(name, _)| name))
        .find_map(version_of);
    let host = host_version();
    match built_for {
        Some(version) if !fits(version, host) => Err(wasmtime::Error::msg(format!(
            "built for bones:extension@{version}, but this application has {host}; \
             rebuild the extension with bones-engine-messages {host}"
        ))),
        _ => Ok(()),
    }
}

/// The version in the name of a contract interface, such as
/// `bones:extension/host-api@4.0.0`; `None` for any other name.
fn version_of(interface: &str) -> Option<&str> {
    let (_, version) = interface.strip_prefix(PACKAGE)?.split_once('@')?;
    Some(version)
}

/// Whether an extension built for `guest` runs on `host`: the same major
/// version and no newer minor one, and for a pre-release the same version.
///
/// - Stricter than wasmtime, which accepts a newer minor version until a call
///   is missing and never notices a message this host does not know.
fn fits(guest: &str, host: &str) -> bool {
    if guest == host {
        return true;
    }
    match (release(guest), release(host)) {
        (Some((guest_major, guest_minor)), Some((host_major, host_minor))) => {
            guest_major == host_major && guest_minor <= host_minor
        }
        _ => false,
    }
}

/// The major and minor number of a release; `None` for a pre-release.
fn release(version: &str) -> Option<(u64, u64)> {
    if version.contains('-') {
        return None;
    }
    let mut numbers = version.split('.').map(|number| number.parse().ok());
    Some((numbers.next()??, numbers.next()??))
}

#[cfg(test)]
mod tests;
