use std::path::Path;

/// The dependency lines a new project's manifests carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependencies {
    /// For the extension: `bones-engine-messages` with its guest bindings.
    pub guest: String,
    /// For the checks: `bones-engine` with its `test` feature, headless.
    pub test: String,
    /// For the application's native executable: `bones-engine`. A kind or an
    /// extension adds its features at the front of the list.
    pub kernel: String,
    /// For the launcher: `bones-engine-lib-deployment`, without features.
    pub launcher: String,
}

impl Dependencies {
    /// Crates.io version pins for the engine, ABI, and deployment library
    /// (ADR-070). A pre-release is pinned exactly with `=`, because Cargo never
    /// selects a pre-release on its own; a release uses a compatible version.
    pub fn crates_io(engine: &str, abi: &str, deployment: &str) -> Self {
        let engine = pin(engine);
        let abi = pin(abi);
        let deployment = pin(deployment);
        Self {
            guest: format!(
                "bones-engine-messages = {{ version = \"{abi}\", features = [\"guest\"] }}"
            ),
            test: format!(
                "bones-engine = {{ version = \"{engine}\", default-features = false, features = [\"test\"] }}"
            ),
            kernel: format!(
                "bones-engine = {{ version = \"{engine}\", features = [\"devtools\", \"deployment\"] }}"
            ),
            launcher: format!("bones-engine-lib-deployment = \"{deployment}\""),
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
                "bones-engine = {{ path = \"{}\", features = [\"devtools\", \"deployment\"] }}",
                path("crates/bones-engine")
            ),
            launcher: format!(
                "bones-engine-lib-deployment = {{ path = \"{}\" }}",
                path("crates/bones-engine-lib-deployment")
            ),
        }
    }
}

/// Formats `version` as a Cargo requirement: exact (`=...`) for pre-releases,
/// compatible (`...`) for stable releases.
pub fn pin(version: &str) -> String {
    match version.contains('-') {
        true => format!("={version}"),
        false => version.to_string(),
    }
}

#[cfg(test)]
mod tests;
