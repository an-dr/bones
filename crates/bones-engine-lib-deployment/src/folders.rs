//! The version folders of an installation, as they are on disk.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Every version folder directly under `install_dir`, newest first. Anything
/// else in it is ignored.
pub fn ordered_version_dirs(install_dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(install_dir) else {
        return Vec::new();
    };
    crate::versions::order_version_folders(entries.flatten().filter_map(|entry| {
        entry.file_type().ok()?.is_dir().then(|| {
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            (entry.path(), modified)
        })
    }))
}

/// The version the launcher starts.
pub fn current_version_dir(install_dir: &Path) -> Option<PathBuf> {
    ordered_version_dirs(install_dir).into_iter().next()
}

/// The version to fall back to: the second newest.
pub fn previous_version_dir(install_dir: &Path) -> Option<PathBuf> {
    ordered_version_dirs(install_dir).into_iter().nth(1)
}

#[cfg(test)]
mod tests;
