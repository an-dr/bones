use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A release build of an application package and its launcher package, one
/// cargo command each. In one command, cargo would compile a library both use
/// with the features of both, and the launcher would grow by the app's.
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
    /// Builds the packages `app` and `launcher` of the workspace in `dir`, each
    /// with a binary of the same name.
    pub fn new(dir: impl AsRef<Path>, app: impl Into<String>, launcher: impl Into<String>) -> Self {
        Self {
            dir: dir.as_ref().to_path_buf(),
            app: app.into(),
            launcher: launcher.into(),
            environment: Vec::new(),
        }
    }

    /// Sets an environment variable for both builds only.
    pub fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.environment.push((key.into(), value.into()));
        self
    }

    /// Runs cargo and returns the two executable paths it reported.
    pub fn run(&self) -> Result<NativeArtifacts, String> {
        Ok(NativeArtifacts {
            app: self.build(&self.app)?,
            launcher: self.build(&self.launcher)?,
        })
    }

    fn build(&self, package: &str) -> Result<PathBuf, String> {
        let output = self
            .command(package)
            .output()
            .map_err(|error| format!("running cargo in {}: {error}", self.dir.display()))?;
        if !output.status.success() {
            return Err(format!(
                "building {package} in {} failed: {}",
                self.dir.display(),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        executable(&String::from_utf8_lossy(&output.stdout), package)
            .ok_or_else(|| format!("cargo produced no executable for {package}"))
    }
}

impl NativeBuild {
    /// The cargo command that builds `package` and nothing else.
    fn command(&self, package: &str) -> Command {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let mut command = Command::new(cargo);
        command.current_dir(&self.dir).args([
            "build",
            "--release",
            "--package",
            package,
            "--bin",
            package,
            "--message-format=json-render-diagnostics",
        ]);
        for (key, value) in &self.environment {
            command.env(key, value);
        }
        command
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
    fn the_launcher_is_built_without_the_app() {
        let build = NativeBuild::new(".", "my-app", "my-launcher");
        let command = build.command("my-launcher");
        let arguments: Vec<_> = command.get_args().filter_map(|arg| arg.to_str()).collect();
        assert!(arguments.contains(&"my-launcher"), "{arguments:?}");
        for both in ["my-app", "--workspace", "--all"] {
            assert!(!arguments.contains(&both), "{arguments:?}");
        }
    }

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
