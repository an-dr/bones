use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A release build of one application package's app and launcher binaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeBuild {
    dir: PathBuf,
    app: String,
    launcher: String,
    environment: Vec<(OsString, OsString)>,
}

/// The two executables Cargo produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeArtifacts {
    /// The versioned application executable.
    pub app: PathBuf,
    /// The launcher payload executable installed at the stable entry point.
    pub launcher: PathBuf,
}

impl NativeBuild {
    /// Builds the two named binary targets of the Cargo package in `dir`.
    pub fn new(dir: impl AsRef<Path>, app: impl Into<String>, launcher: impl Into<String>) -> Self {
        Self {
            dir: dir.as_ref().to_path_buf(),
            app: app.into(),
            launcher: launcher.into(),
            environment: Vec::new(),
        }
    }

    /// Sets an environment variable for this build only.
    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.environment.push((key.into(), value.into()));
        self
    }

    /// Runs Cargo and returns the two executable paths it reported.
    pub fn run(&self) -> Result<NativeArtifacts, String> {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let mut command = Command::new(cargo);
        command.current_dir(&self.dir).args([
            "build",
            "--release",
            "--bin",
            &self.app,
            "--bin",
            &self.launcher,
            "--message-format=json-render-diagnostics",
        ]);
        for (key, value) in &self.environment {
            command.env(key, value);
        }
        let output = command
            .output()
            .map_err(|error| format!("running cargo in {}: {error}", self.dir.display()))?;
        if !output.status.success() {
            return Err(format!(
                "building app and launcher in {} failed: {}",
                self.dir.display(),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let messages = String::from_utf8_lossy(&output.stdout);
        let app = executable(&messages, &self.app)
            .ok_or_else(|| format!("cargo produced no executable for binary {}", self.app))?;
        let launcher = executable(&messages, &self.launcher)
            .ok_or_else(|| format!("cargo produced no executable for binary {}", self.launcher))?;
        Ok(NativeArtifacts { app, launcher })
    }
}

fn executable(messages: &str, name: &str) -> Option<PathBuf> {
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| message["reason"] == "compiler-artifact")
        .filter(|message| message["target"]["name"] == name)
        .filter(|message| {
            message["target"]["kind"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "bin"))
        })
        .filter_map(|message| message["executable"].as_str().map(PathBuf::from))
        .next_back()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_the_requested_binary_artifact() {
        let messages = concat!(
            "{\"reason\":\"compiler-artifact\",\"target\":{\"name\":\"my-app\",\"kind\":[\"lib\"]},\"executable\":\"wrong\"}\n",
            "{\"reason\":\"compiler-artifact\",\"target\":{\"name\":\"my-app\",\"kind\":[\"bin\"]},\"executable\":\"target/my-app\"}\n",
            "{\"reason\":\"compiler-artifact\",\"target\":{\"name\":\"my-launcher\",\"kind\":[\"bin\"]},\"executable\":\"target/my-launcher\"}\n",
        );
        assert_eq!(
            executable(messages, "my-app"),
            Some(PathBuf::from("target/my-app"))
        );
        assert_eq!(
            executable(messages, "my-launcher"),
            Some(PathBuf::from("target/my-launcher"))
        );
        assert_eq!(executable(messages, "missing"), None);
    }
}
