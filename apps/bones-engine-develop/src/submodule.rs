//! A project that vendors bones as a git submodule (ADR-047).
//!
//! - The submodule is checked out at a tag, so a clone with `--recursive`
//!   holds the engine source, and the project's path dependencies point at it.
//! - `protocol.file.allow=always` lets the repository be a local path, as
//!   `BONES_REPOSITORY` is in tests and CI; git refuses it by default.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::source::Source;
use crate::Result;

#[cfg(test)]
mod tests;

/// Makes `root` a git repository unless it is inside one already.
pub fn ensure_repository(root: &Path) -> Result {
    let inside = Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|output| output.status.success());
    match inside {
        true => Ok(()),
        false => git(root, &["init", "--quiet"]),
    }
}

/// Adds the repository at `url` as a submodule at `path` (relative to
/// `root`), checked out at `tag` with its own submodules.
///
/// When the tag cannot be used, the submodule is removed again, so the same
/// command works with another tag.
pub fn add(root: &Path, path: &str, url: &str, tag: &str) -> Result<PathBuf> {
    eprintln!("Adding {url} at {tag} as the submodule {path}");
    git(
        root,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            url,
            path,
        ],
    )?;
    let checkout = root.join(path);
    let usable =
        checkout_revision(&checkout, tag).and_then(|()| Source::at(&checkout).check_supported());
    if let Err(error) = usable {
        return Err(match remove_added(root, path) {
            Ok(()) => error,
            Err(left) => format!("{error}\nthe submodule {path} could not be removed: {left}"),
        });
    }
    Ok(checkout)
}

/// Removes the submodule [`add`] just added, which nothing has committed yet.
fn remove_added(root: &Path, path: &str) -> Result {
    // Git keeps the submodule's repository in the project's own git folder,
    // and refuses to add the same path again while it is there.
    let repository = output(&root.join(path), &["rev-parse", "--absolute-git-dir"])?;
    let project = PathBuf::from(output(root, &["rev-parse", "--show-toplevel"])?);
    git(root, &["rm", "--force", "--quiet", path])?;
    std::fs::remove_dir_all(&repository)
        .map_err(|error| format!("removing {repository}: {error}"))?;
    // Without another submodule, `git rm` leaves an empty file behind.
    let modules = project.join(".gitmodules");
    if std::fs::metadata(&modules).is_ok_and(|file| file.len() == 0) {
        git(&project, &["rm", "--force", "--quiet", ".gitmodules"])?;
    }
    Ok(())
}

/// Moves the submodule at `checkout` to `tag`, or leaves it at the commit it
/// had when this tool does not work with the engine at `tag`.
pub fn move_to(checkout: &Path, tag: &str) -> Result {
    let before = output(checkout, &["rev-parse", "HEAD"])?;
    let moved =
        checkout_revision(checkout, tag).and_then(|()| Source::at(checkout).check_supported());
    let Err(error) = moved else {
        return Ok(());
    };
    Err(match checkout_revision(checkout, &before) {
        Ok(()) => error,
        Err(left) => format!("{error}\nthe submodule could not go back to {before}: {left}"),
    })
}

/// Checks out `revision`, a tag or a commit, with its submodules.
fn checkout_revision(checkout: &Path, revision: &str) -> Result {
    git(checkout, &["fetch", "--quiet", "--tags", "origin"])?;
    git(
        checkout,
        &[
            "-c",
            "advice.detachedHead=false",
            "checkout",
            "--quiet",
            revision,
        ],
    )?;
    git(
        checkout,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "update",
            "--init",
            "--recursive",
            "--quiet",
        ],
    )
}

fn git(dir: &Path, args: &[&str]) -> Result {
    let status = Command::new("git")
        .current_dir(dir)
        .args(args)
        .status()
        .map_err(|error| format!("running git: {error}; install git"))?;
    match status.success() {
        true => Ok(()),
        false => Err(format!(
            "git {} failed in {}; its output is above",
            args.join(" "),
            dir.display()
        )),
    }
}

/// What `git args` prints in `dir`, without the line end.
fn output(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|error| format!("running git: {error}; install git"))?;
    match output.status.success() {
        true => Ok(String::from_utf8_lossy(&output.stdout).trim().to_string()),
        false => Err(format!(
            "git {} failed in {}: {}",
            args.join(" "),
            dir.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        )),
    }
}
