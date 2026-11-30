use std::path::Path;

use crate::repository;

/// The dependency lines a new project's manifests carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependencies {
    /// For the extension: `bones-messages` with its guest bindings.
    pub guest: String,
    /// For the checks: `bones-test`.
    pub test: String,
    /// For the application's native executable: `bones-kernel`.
    pub kernel: String,
    /// For the stable launcher: `bones-execs`, which holds its runtime.
    pub launcher: String,
}

impl Dependencies {
    /// The engine tag `tag` and the ABI tag of the line it implements.
    pub fn tagged(tag: &str, abi: &str) -> Self {
        let engine = format!("tag = \"{tag}\"");
        let abi = format!("tag = \"abi-v{abi}\"");
        let repository = repository::url();
        Self {
            guest: format!("bones-messages = {{ git = \"{repository}\", {abi}, features = [\"guest\"] }}"),
            test: format!("bones-test = {{ git = \"{repository}\", {engine} }}"),
            kernel: format!(
                "bones-kernel = {{ git = \"{repository}\", {engine}, features = [\"wasm\", \"devtools\", \"install\"] }}"
            ),
            launcher: format!("bones-execs = {{ git = \"{repository}\", {engine} }}"),
        }
    }

    /// A local bones checkout, for a project built against unreleased work.
    pub fn local(checkout: &Path) -> Self {
        let path = |crate_dir: &str| {
            checkout
                .join(crate_dir)
                .to_string_lossy()
                .replace('\\', "/")
        };
        Self {
            guest: format!(
                "bones-messages = {{ path = \"{}\", features = [\"guest\"] }}",
                path("crates/bones-messages")
            ),
            test: format!(
                "bones-test = {{ path = \"{}\" }}",
                path("crates/bones-test")
            ),
            kernel: format!(
                "bones-kernel = {{ path = \"{}\", features = [\"wasm\", \"devtools\", \"install\"] }}",
                path("crates/bones-kernel")
            ),
            launcher: format!(
                "bones-execs = {{ path = \"{}\" }}",
                path("crates/bones-execs")
            ),
        }
    }
}

#[cfg(test)]
mod tests;
