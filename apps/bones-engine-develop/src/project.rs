use std::path::{Path, PathBuf};

use crate::{supported, Result};

/// A project `bones-develop new` laid out with an `app/` package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub root: PathBuf,
    /// The product name; also the optional extension package name.
    pub name: String,
}

impl Project {
    /// The project containing the current directory, when its engine is one
    /// this tool works with.
    pub fn find() -> Result<Self> {
        let project = Self::locate()?;
        project.check_supported()?;
        Ok(project)
    }

    /// The project containing the current directory, whatever its engine.
    pub fn locate() -> Result<Self> {
        let start = std::env::current_dir().map_err(|error| error.to_string())?;
        Self::find_from(&start)
    }

    /// Fails when the project is built on an engine that is too old.
    pub fn check_supported(&self) -> Result {
        // The engine's crate had this name in every release before 7.0.
        if read(&self.root.join("app/Cargo.toml"))?.contains("bones-kernel") {
            return Err(supported::too_old("this project's engine"));
        }
        match (self.engine_checkout(), self.pinned_engine()) {
            (Some(checkout), _) => check_checkout(&checkout),
            (None, Some(version)) => supported::check_spec(&version),
            (None, None) => Ok(()),
        }
    }

    /// The nearest directory at or above `start` that holds a workspace and
    /// `app/Cargo.toml`.
    pub fn find_from(start: &Path) -> Result<Self> {
        let root = start
            .ancestors()
            .find(|dir| dir.join("Cargo.toml").is_file() && dir.join("app/Cargo.toml").is_file())
            .ok_or_else(|| {
                format!(
                    "{} is not inside an app-owned bones project (Cargo.toml beside app/); \
                     create one with bones-develop new <name>",
                    start.display()
                )
            })?
            .to_path_buf();
        let manifest = read(&root.join("app/Cargo.toml"))?;
        let name = package_name(&manifest)
            .and_then(|name| name.strip_suffix("-app"))
            .ok_or("app/Cargo.toml must name its package <product>-app")?
            .to_string();
        Ok(Self { root, name })
    }

    /// Whether this product has a WASM guest crate to build and hot-reload.
    pub fn has_guest(&self) -> bool {
        self.root.join("extension/Cargo.toml").is_file()
    }

    /// The ABI version the extension pins (crates.io version or legacy `abi-v*`
    /// tag), or `None` for a path dependency.
    pub fn pinned_abi(&self) -> Option<String> {
        let manifest = read(&self.root.join("extension/Cargo.toml")).ok()?;
        dependency_version(&manifest, "bones-engine-messages")
            .or_else(|| legacy_tag(&manifest, "abi-v"))
    }

    /// The engine version the project's manifests pin (crates.io version or
    /// legacy `v*` tag), if they pin one rather than a local checkout.
    pub fn pinned_engine(&self) -> Option<String> {
        ["app/Cargo.toml", "checks/Cargo.toml"]
            .iter()
            .find_map(|manifest| {
                let manifest = read(&self.root.join(manifest)).ok()?;
                dependency_version(&manifest, "bones-engine")
                    .or_else(|| legacy_tag(&manifest, "v").map(|v| format!("v{v}")))
            })
    }

    /// The bones checkout the project's path dependencies point into, when it
    /// depends on one rather than on crates.io.
    pub fn engine_checkout(&self) -> Option<PathBuf> {
        ["app/Cargo.toml", "checks/Cargo.toml"]
            .iter()
            .find_map(|relative| {
                let manifest_path = self.root.join(relative);
                let manifest = read(&manifest_path).ok()?;
                manifest.lines().find_map(|line| {
                    let start = line.find("path = \"")? + "path = \"".len();
                    let end = line[start..].find('"')? + start;
                    let crate_dir = &line[start..end];
                    let checkout = crate_dir.strip_suffix("/crates/bones-engine")?;
                    let dir = manifest_path.parent()?.join(checkout).canonicalize().ok()?;
                    let text = dir.to_string_lossy();
                    let dir =
                        PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text).to_string());
                    dir.join("crates/bones-engine/Cargo.toml")
                        .is_file()
                        .then_some(dir)
                })
            })
    }

    /// Where the application loads the extension from.
    pub fn installed_wasm(&self) -> PathBuf {
        self.root
            .join(".bones/extensions")
            .join(format!("{}.wasm", self.name.replace('-', "_")))
    }

    /// Builds the optional guest for `wasm32-wasip2` and places it where the
    /// application loads it; a running guest host hot-reloads it.
    pub fn build(&self) -> Result<Option<PathBuf>> {
        if !self.has_guest() {
            return Ok(None);
        }
        let built = bones_engine::build::Build::new(&self.root)
            .package(&self.name)
            .show_diagnostics()
            .run()?;
        let installed = self.installed_wasm();
        std::fs::create_dir_all(installed.parent().unwrap())
            .map_err(|error| format!("creating .bones/extensions: {error}"))?;
        std::fs::copy(&built, &installed).map_err(|error| {
            format!(
                "copying {} to {}: {error}",
                built.display(),
                installed.display()
            )
        })?;
        // Status goes to stderr: under `bones-develop mcp`, stdout is the protocol.
        eprintln!("Installed {}", installed.display());
        Ok(Some(installed))
    }

    /// Builds the extension and both native executables for distribution.
    pub fn build_product(&self) -> Result<bones_engine::build::NativeArtifacts> {
        let extension = self.build()?;
        let built = bones_engine::build::NativeBuild::new(
            &self.root,
            format!("{}-app", self.name),
            format!("{}-launcher", self.name),
        )
        .run()?;
        let dist = self.root.join("dist");
        std::fs::create_dir_all(dist.join("extensions"))
            .map_err(|error| format!("creating {}: {error}", dist.display()))?;
        let copy = |source: &Path, destination: &Path| {
            std::fs::copy(source, destination)
                .map(|_| destination.to_path_buf())
                .map_err(|error| {
                    format!(
                        "copying {} to {}: {error}",
                        source.display(),
                        destination.display()
                    )
                })
        };
        let app = copy(&built.app, &dist.join(built.app.file_name().unwrap()))?;
        let launcher = copy(
            &built.launcher,
            &dist.join(built.launcher.file_name().unwrap()),
        )?;
        if let Some(extension) = extension {
            copy(
                &extension,
                &dist.join("extensions").join(extension.file_name().unwrap()),
            )?;
        }
        Ok(bones_engine::build::NativeArtifacts { app, launcher })
    }
}

/// Parses a crates.io version pin for `crate_name` from a manifest, supporting
/// both `crate_name = "7.0.0"` and `crate_name = { version = "=7.0.0-pre.1", ... }`.
fn dependency_version(manifest: &str, crate_name: &str) -> Option<String> {
    let prefix = format!("{crate_name} =");
    manifest.lines().find_map(|line| {
        let rest = line.trim().strip_prefix(&prefix)?.trim();
        if let Some(quoted) = rest.strip_prefix('"') {
            let end = quoted.find('"')?;
            return Some(quoted[..end].to_string());
        }
        let at = rest.find("version = \"")? + "version = \"".len();
        let end = rest[at..].find('"')? + at;
        Some(rest[at..end].to_string())
    })
}

/// Fallback for legacy Git tag pins (`tag = "v..."` / `tag = "abi-v..."`).
fn legacy_tag(manifest: &str, prefix: &str) -> Option<String> {
    let needle = format!("tag = \"{prefix}");
    let start = manifest.find(&needle)? + needle.len();
    let end = manifest[start..].find('"')? + start;
    Some(manifest[start..end].to_string())
}

/// Checks that a local bones checkout's root `Cargo.toml` has a supported version.
fn check_checkout(checkout: &Path) -> Result {
    let manifest = read(&checkout.join("Cargo.toml"))?;
    let version = manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix("version = \""))
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| format!("{} has no version", checkout.join("Cargo.toml").display()))?;
    supported::check_spec(version)
}

/// The `name = "…"` of a manifest's `[package]`.
fn package_name(manifest: &str) -> Option<&str> {
    manifest
        .lines()
        .skip_while(|line| line.trim() != "[package]")
        .find_map(|line| line.trim().strip_prefix("name = \""))
        .and_then(|rest| rest.strip_suffix('"'))
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|error| format!("reading {}: {error}", path.display()))
}

#[cfg(test)]
mod tests;
