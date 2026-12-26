//! Generates editable source for one bones application and its launcher, and
//! supplies the launcher's runtime in [`launcher`].

#![warn(missing_docs)]

pub use bones_engine_lib_deployment::launcher;

/// A file the caller writes relative to the generated application package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    /// Path within the application package.
    pub path: &'static str,
    /// Complete UTF-8 file content.
    pub contents: String,
}

/// Inputs for one package with an application and launcher binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    name: String,
    title: String,
    kernel_dependency: String,
    execs_dependency: String,
    app_source: Option<String>,
}

impl Spec {
    /// Describes a generated application package.
    ///
    /// `kernel_dependency` enables `install` and `presentation`; the launcher
    /// links only `execs_dependency`, the line for this crate. Both are complete
    /// TOML lines, pinned to the same engine source.
    pub fn new(
        name: impl Into<String>,
        title: impl Into<String>,
        kernel_dependency: impl Into<String>,
        execs_dependency: impl Into<String>,
    ) -> Result<Self, String> {
        let name = name.into();
        if !valid_name(&name) {
            return Err(format!(
                "'{name}' is not an application name: use lowercase letters, digits, - or _, starting and ending with a letter or digit"
            ));
        }
        Ok(Self {
            name,
            title: title.into(),
            kernel_dependency: kernel_dependency.into(),
            execs_dependency: execs_dependency.into(),
            app_source: None,
        })
    }

    /// Replaces the default application composition with editable source.
    ///
    /// The source defines `pub fn run(config: InstallConfig) -> Result<(), String>`.
    pub fn with_app_source(mut self, source: impl Into<String>) -> Self {
        self.app_source = Some(source.into());
        self
    }

    /// Returns every source and manifest file for the application package.
    pub fn files(&self) -> Vec<GeneratedFile> {
        let name = &self.name;
        let title = format!("{:?}", self.title);
        let install_env = format!("{}_INSTALL_DIR", name.replace('-', "_").to_uppercase());
        let manifest = format!(
            "[package]\nname = \"{name}-app\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[[bin]]\nname = \"{name}-app\"\npath = \"src/main.rs\"\n\n[[bin]]\nname = \"{name}-launcher\"\npath = \"src/launcher.rs\"\n\n[dependencies]\n{}\n{}\n",
            self.kernel_dependency, self.execs_dependency
        );
        let main = include_str!("main.rs.txt")
            .replace("{{install_env}}", &install_env)
            .replace("{{name}}", name);
        let app = self
            .app_source
            .clone()
            .unwrap_or_else(|| include_str!("app.rs.txt").replace("{{title}}", &title));
        let launcher = include_str!("launcher.rs.txt").replace("{{name}}", name);
        vec![
            GeneratedFile {
                path: "Cargo.toml",
                contents: manifest,
            },
            GeneratedFile {
                path: "src/main.rs",
                contents: main,
            },
            GeneratedFile {
                path: "src/app.rs",
                contents: app,
            },
            GeneratedFile {
                path: "src/launcher.rs",
                contents: launcher,
            },
        ]
    }
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let last = name.chars().last().unwrap_or(first);
    first.is_ascii_lowercase()
        && last.is_ascii_alphanumeric()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && !matches!(name, "con" | "prn" | "aux" | "nul")
        && !(name.len() == 4
            && (name.starts_with("com") || name.starts_with("lpt"))
            && name.as_bytes()[3].is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_package_name_drives_both_binaries_and_install_identity() {
        let files = Spec::new(
            "cozy-tools",
            "Cozy Tools",
            "bones-engine = { path = \"bones-engine\", features = [\"install\"] }",
            "bones-engine-execs = { path = \"bones-engine-execs\" }",
        )
        .unwrap()
        .files();
        let file = |path| {
            files
                .iter()
                .find(|file| file.path == path)
                .unwrap()
                .contents
                .as_str()
        };
        assert!(file("Cargo.toml").contains("name = \"cozy-tools-app\""));
        assert!(file("Cargo.toml").contains("name = \"cozy-tools-launcher\""));
        assert!(file("src/main.rs").contains("COZY_TOOLS_INSTALL_DIR"));
        assert!(file("src/main.rs").contains("launcher_stem: \"cozy-tools\""));
        assert!(file("src/launcher.rs").contains("cozy-tools-app"));
        assert!(file("src/app.rs").contains("\"Cozy Tools\""));
    }

    #[test]
    fn rejects_names_that_cannot_be_executable_stems() {
        for name in ["", "My App", "-app", "app-", "con", "com1"] {
            assert!(Spec::new(name, name, "kernel", "execs").is_err(), "{name}");
        }
    }

    #[test]
    fn an_application_can_replace_the_default_composition() {
        let files = Spec::new("demo", "Demo", "kernel", "execs")
            .unwrap()
            .with_app_source("pub fn run() {}\n")
            .files();
        assert_eq!(files[2].contents, "pub fn run() {}\n");
    }
}
