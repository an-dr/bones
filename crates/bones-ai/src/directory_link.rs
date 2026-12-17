//! Links to folders. On Windows a junction, because a symbolic link there
//! needs a privilege ordinary users do not have.

use std::io;
use std::path::{Path, PathBuf};

pub fn is_link(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink())
}

/// Where the link at `path` points, whether or not that exists.
pub fn target(path: &Path) -> Option<PathBuf> {
    std::fs::read_link(path).ok()
}

pub fn create(target: &Path, link: &Path) -> io::Result<()> {
    #[cfg(windows)]
    return junction::create(target, link);
    #[cfg(not(windows))]
    std::os::unix::fs::symlink(target, link)
}

/// Removes the link and leaves what it points to.
pub fn remove(link: &Path) -> io::Result<()> {
    #[cfg(windows)]
    return std::fs::remove_dir(link);
    #[cfg(not(windows))]
    std::fs::remove_file(link)
}

/// Whether two paths name the same place, also when neither exists any more.
pub fn same_path(left: &Path, right: &Path) -> bool {
    comparable(left) == comparable(right)
}

fn comparable(path: &Path) -> PathBuf {
    // The parent can still be resolved when the folder itself is gone.
    let resolved = std::fs::canonicalize(path).ok().or_else(|| {
        let parent = std::fs::canonicalize(path.parent()?).ok()?;
        Some(parent.join(path.file_name()?))
    });
    let path = resolved.unwrap_or_else(|| path.to_path_buf());
    if cfg!(windows) {
        let text = path.to_string_lossy().to_lowercase();
        PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
    } else {
        path
    }
}
