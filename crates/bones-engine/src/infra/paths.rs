use std::path::{Path, PathBuf};

/// Resolves a relative path against the running executable's directory so a
/// shipped build behaves the same regardless of the process's current working
/// directory. Absolute paths pass through unchanged.
pub(crate) fn resolve_relative_to_exe(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        return path;
    }
    match exe_dir() {
        Some(dir) => dir.join(path),
        None => path,
    }
}

pub(crate) fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests;
