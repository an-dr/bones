//! Who may name whom inside `bones-engine` (ADR-067). The engine's parts are
//! modules of one crate, and Rust cannot keep one module's `pub(crate)` items
//! from a sibling, so `cargo xtask lint` reads the source instead:
//!
//! | Part                  | May name                                     |
//! |-----------------------|----------------------------------------------|
//! | `infra`               | itself                                       |
//! | `support/<name>`      | itself and `infra::permissions`              |
//! | `modules/<name>`      | itself and `infra`                           |
//! | `modules/game_engine/<part>` | itself, `infra`, and `components`     |
//! | `modules/game_engine/components` | itself                            |
//! | `build`               | itself                                       |
//! | `test`                | itself, `build`, and the crate's public API  |
//! | the crate root, `kernel` | everything                                |
//!
//! It also holds `bones-engine-lib-*` apart from `bones-engine`: those
//! libraries serve programs that do not run on the engine.

mod paths;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use crate::metadata::{cargo_metadata, packages};
use crate::Result;

const SOURCE: &str = "crates/bones-engine/src";

/// The crate's private top-level modules; any other name at the root is
/// public API.
const PRIVATE: [&str; 4] = ["infra", "kernel", "modules", "support"];

pub fn check(root: &Path) -> Result {
    println!("==> Checking what each part of bones-engine names...");
    let named = forbidden_names(root)?;
    if !named.is_empty() {
        return Err(format!(
            "{}\n\nParts of bones-engine stay apart (ADR-067). A module reaches another over the \
             bus or through a service (ADR-031), only `kernel` joins modules, and `test` uses the \
             public API.",
            named.join("\n")
        ));
    }
    let libraries = libraries_on_the_engine(&cargo_metadata(root, &["--no-deps"])?);
    if !libraries.is_empty() {
        return Err(format!(
            "{} depends on bones-engine. A bones-engine-lib-* crate works without the engine \
             (ADR-067): move what needs the engine into a module of bones-engine.",
            libraries.join(", ")
        ));
    }
    Ok(())
}

/// Every name in the engine's source that its part may not use, as
/// `file:line: what`.
fn forbidden_names(root: &Path) -> Result<Vec<String>> {
    let source = root.join(SOURCE);
    let mut violations = Vec::new();
    for file in rust_files(&source)? {
        let module = module_of(file.strip_prefix(&source).map_err(|e| e.to_string())?);
        let text = std::fs::read_to_string(&file)
            .map_err(|error| format!("reading {}: {error}", file.display()))?;
        let display = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        for (line, violation) in violations_in(&module, &text)
            .map_err(|error| format!("reading {}: {error}", file.display()))?
        {
            violations.push(format!("{display}:{line}: {violation}"));
        }
        for (line, violation) in bridge_violations_in(&module, &text) {
            violations.push(format!("{display}:{line}: {violation}"));
        }
    }
    Ok(violations)
}

fn rust_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let failed = |error| format!("reading {}: {error}", dir.display());
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        if path.is_dir() {
            files.extend(rust_files(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(files)
}

/// The module path a source file holds: `modules/tray/icon.rs` is
/// `modules::tray::icon`.
fn module_of(relative: &Path) -> Vec<String> {
    let mut module: Vec<String> = relative
        .with_extension("")
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect();
    if matches!(module.last().map(String::as_str), Some("lib" | "mod")) {
        module.pop();
    }
    module
}

/// Every path in `text` that the part holding `module` may not name, with
/// its line.
fn violations_in(module: &[String], text: &str) -> Result<Vec<(usize, String)>> {
    let named = paths::named_in(module, text)?;
    Ok(named
        .into_iter()
        .filter(|(_, target)| !may_name(module, target))
        .map(|(line, target)| {
            let message = format!(
                "`{}` names `crate::{}`",
                part_of(module).join("::"),
                target.join("::")
            );
            (line, message)
        })
        .collect())
}

/// The part of the crate a module belongs to: the longest prefix that the
/// rules treat as one.
fn part_of(module: &[String]) -> &[String] {
    let depth = match module.first().map(String::as_str) {
        // The game engine's own tests belong to its composition, not to a part.
        Some("modules") if module.get(2).is_some_and(|name| name == "tests") => 2,
        Some("modules") if module.starts_with(&game_engine()) => 3,
        Some("modules" | "support") => 2,
        _ => 1,
    };
    &module[..depth.min(module.len())]
}

/// The one module with parts of its own, which are apart as modules are: they
/// share only the `components` contract (ADR-059).
fn game_engine() -> [String; 2] {
    ["modules", "game_engine"].map(String::from)
}

fn may_name(from: &[String], target: &[String]) -> bool {
    let part = part_of(from);
    if target.starts_with(part) {
        return true;
    }
    let first = target.first().map(String::as_str);
    match part.first().map(String::as_str) {
        Some("modules") if part.len() == 2 => first == Some("infra"),
        Some("modules") if part.len() == 3 => {
            let components = [&game_engine()[..], &["components".to_string()]].concat();
            match part[2].as_str() {
                "components" => false,
                _ => first == Some("infra") || target.starts_with(&components),
            }
        }
        Some("test") => first.is_some_and(|name| !PRIVATE.contains(&name)),
        Some("infra" | "build") => false,
        Some("support") if part.len() == 2 && part[1] == "consent" => {
            target.starts_with(&["infra", "permissions"].map(String::from))
        }
        Some("support") if part.len() == 2 => false,
        _ => true,
    }
}

/// An optional library `bones_engine_lib_<name>` may be imported inside
/// `bones-engine` only by its matching `modules/bridge_<name>` bridge module
/// (ADR-071). Bridge modules must implement `BridgeModule`, never `Module` or
/// `Handler` directly.
fn bridge_violations_in(module: &[String], text: &str) -> Vec<(usize, String)> {
    let part = part_of(module);
    let is_bridge_module =
        part.len() == 2 && part[0] == "modules" && part[1].starts_with("bridge_");
    let mut violations = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if is_bridge_module && implements_raw_module_or_handler(trimmed) {
            violations.push((
                index + 1,
                format!(
                    "`{}` implements `Module` or `Handler` directly; implement `BridgeModule` wrapped in `Bridge` instead (ADR-071)",
                    part.join("::")
                ),
            ));
        }
        let mut rest = trimmed;
        while let Some(pos) = rest.find("bones_engine_lib_") {
            let after = &rest[pos + "bones_engine_lib_".len()..];
            let lib_name: String = after
                .chars()
                .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
                .collect();
            if !lib_name.is_empty() {
                let expected = format!("bridge_{lib_name}");
                let allowed = part.len() == 2 && part[0] == "modules" && part[1] == expected;
                if !allowed {
                    let owner = if part.is_empty() {
                        "crate root".to_string()
                    } else {
                        part.join("::")
                    };
                    violations.push((
                        index + 1,
                        format!(
                            "`{owner}` names `bones_engine_lib_{lib_name}` outside `modules/{expected}` (ADR-071)"
                        ),
                    ));
                }
            }
            rest = after;
        }
    }
    violations
}

/// Detects `impl ... Module for` or `impl ... Handler for` (including qualified
/// paths like `bus::Module` and generic `impl<T>`) by token scanning.
fn implements_raw_module_or_handler(line: &str) -> bool {
    let tokens: Vec<&str> = line
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .filter(|tok| !tok.is_empty())
        .collect();
    if tokens.first() != Some(&"impl") {
        return false;
    }
    let Some(for_pos) = tokens.iter().position(|&tok| tok == "for") else {
        return false;
    };
    for_pos >= 2 && matches!(tokens[for_pos - 1], "Module" | "Handler")
}

/// The `bones-engine-lib-*` packages of `metadata` that depend on
/// `bones-engine` or `bones-engine-messages`, for any target and in tests too
/// (ADR-071).
fn libraries_on_the_engine(metadata: &serde_json::Value) -> Vec<String> {
    packages(metadata)
        .filter(|package| {
            package["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|dependency| {
                    matches!(
                        dependency["name"].as_str(),
                        Some("bones-engine" | "bones-engine-messages")
                    )
                })
        })
        .filter_map(|package| package["name"].as_str())
        .filter(|name| name.starts_with("bones-engine-lib-"))
        .map(str::to_string)
        .collect()
}
