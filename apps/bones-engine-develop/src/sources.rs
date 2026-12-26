//! Cache bones release source tags for templates, pins, and the message contract.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{repository, Result};

/// The source of `tag` from `url`, cloned once with its submodules.
pub fn source(home: &Path, url: &str, tag: &str) -> Result<PathBuf> {
    check_tag(tag)?;
    let dir = home.join("sources").join(tag);
    if dir.join("Cargo.toml").is_file() {
        return Ok(dir);
    }
    let partial = home.join("sources").join(format!("{tag}.partial"));
    if partial.exists() {
        std::fs::remove_dir_all(&partial)
            .map_err(|error| format!("removing {}: {error}", partial.display()))?;
    }
    std::fs::create_dir_all(home.join("sources"))
        .map_err(|error| format!("creating {}: {error}", home.display()))?;
    eprintln!("Fetching {tag} from {url}");
    let status = Command::new("git")
        .args([
            "-c",
            "advice.detachedHead=false",
            "clone",
            "--quiet",
            "--depth",
            "1",
        ])
        .args([
            "--branch",
            tag,
            "--recurse-submodules",
            "--shallow-submodules",
            url,
        ])
        .arg(&partial)
        .status()
        .map_err(|error| format!("running git clone: {error}"))?;
    if !status.success() {
        return Err("git clone failed; its output is above".into());
    }
    std::fs::rename(&partial, &dir)
        .map_err(|error| format!("moving the clone to {}: {error}", dir.display()))?;
    Ok(dir)
}

/// The repository's `v*` tags, oldest first by numeric version.
pub fn remote_tags() -> Result<Vec<String>> {
    let url = repository::url();
    let output = Command::new("git")
        .args(["ls-remote", "--tags", "--refs", &url, "v*"])
        .output()
        .map_err(|error| format!("running git: {error}; install git"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-remote {url} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let mut tags: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            line.split_once("refs/tags/")
                .map(|(_, tag)| tag.to_string())
        })
        .collect();
    tags.sort_by_key(|tag| version_key(tag));
    Ok(tags)
}

fn check_tag(tag: &str) -> Result {
    let ok = !tag.is_empty()
        && !tag.starts_with('-')
        && !tag.contains("..")
        && tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    if ok {
        Ok(())
    } else {
        Err(format!("{tag:?} is not a tag name"))
    }
}

fn version_key(tag: &str) -> Vec<u64> {
    tag.trim_start_matches('v')
        .split(['.', '-'])
        .map_while(|part| part.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests;
