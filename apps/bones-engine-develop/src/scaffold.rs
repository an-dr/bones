//! The application and launcher packages of a generated project, as source the
//! product keeps and edits (ADR-055).

const APP_MANIFEST: &str = include_str!("../templates/scaffold/app.Cargo.toml");
const LAUNCHER_MANIFEST: &str = include_str!("../templates/scaffold/launcher.Cargo.toml");
const MAIN: &str = include_str!("../templates/scaffold/main.rs");
const LAUNCHER: &str = include_str!("../templates/scaffold/launcher.rs");

/// Every file of the two packages, by its path in the project.
///
/// - `kernel` and `launcher` are complete dependency lines: `bones-engine` with
///   its features, and `bones-engine-lib-deployment` without any.
/// - `app_source` is `app/src/app.rs`, which defines
///   `pub fn run(config: InstallConfig) -> Result<(), String>`.
/// - `template` returns a template by its path under `templates/`, given the
///   copy compiled into this tool, as `Source::template` does.
/// - One name drives both executables and the install identity, so the two
///   agree without a configuration file. It must pass [`is_valid_name`].
pub fn files(
    name: &str,
    kernel: &str,
    launcher: &str,
    app_source: String,
    template: impl Fn(&str, &str) -> String,
) -> Vec<(&'static str, String)> {
    let install_env = format!("{}_INSTALL_DIR", name.replace('-', "_").to_uppercase());
    let fill = |path: &str, compiled: &str| {
        template(path, compiled)
            .replace("{{install_env}}", &install_env)
            .replace("{{kernel_dep}}", kernel)
            .replace("{{launcher_dep}}", launcher)
            .replace("{{name}}", name)
    };
    vec![
        (
            "app/Cargo.toml",
            fill("scaffold/app.Cargo.toml", APP_MANIFEST),
        ),
        ("app/src/main.rs", fill("scaffold/main.rs", MAIN)),
        ("app/src/app.rs", app_source),
        (
            "launcher/Cargo.toml",
            fill("scaffold/launcher.Cargo.toml", LAUNCHER_MANIFEST),
        ),
        (
            "launcher/src/main.rs",
            fill("scaffold/launcher.rs", LAUNCHER),
        ),
    ]
}

/// Whether `name` can start the name of an executable on every platform.
pub fn is_valid_name(name: &str) -> bool {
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
mod tests;
