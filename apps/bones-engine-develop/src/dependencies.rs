use std::path::Path;

use crate::repository;

/// The dependency lines a new project's manifests carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependencies {
    /// For the extension: `bones-engine-messages` with its guest bindings.
    pub guest: String,
    /// For the checks: `bones-engine` with its `test` feature, headless.
    pub test: String,
    /// For the application's native executable: `bones-engine`.
    pub kernel: String,
    /// For the launcher: `bones-engine-lib-deployment`, without features.
    pub launcher: String,
}

impl Dependencies {
    /// The engine tag `tag` and the ABI tag of the line it implements.
    pub fn tagged(tag: &str, abi: &str) -> Self {
        let engine = format!("tag = \"{tag}\"");
        let abi = format!("tag = \"abi-v{abi}\"");
        let repository = repository::url();
        Self {
            guest: format!("bones-engine-messages = {{ git = \"{repository}\", {abi}, features = [\"guest\"] }}"),
            test: format!(
                "bones-engine = {{ git = \"{repository}\", {engine}, default-features = false, features = [\"test\"] }}"
            ),
            kernel: format!(
                "bones-engine = {{ git = \"{repository}\", {engine}, features = [\"wasm\", \"devtools\", \"install\"] }}"
            ),
            launcher: format!("bones-engine-lib-deployment = {{ git = \"{repository}\", {engine} }}"),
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
                "bones-engine-messages = {{ path = \"{}\", features = [\"guest\"] }}",
                path("crates/bones-engine-messages")
            ),
            test: format!(
                "bones-engine = {{ path = \"{}\", default-features = false, features = [\"test\"] }}",
                path("crates/bones-engine")
            ),
            kernel: format!(
                "bones-engine = {{ path = \"{}\", features = [\"wasm\", \"devtools\", \"install\"] }}",
                path("crates/bones-engine")
            ),
            launcher: format!(
                "bones-engine-lib-deployment = {{ path = \"{}\" }}",
                path("crates/bones-engine-lib-deployment")
            ),
        }
    }
}

#[cfg(test)]
mod tests;
