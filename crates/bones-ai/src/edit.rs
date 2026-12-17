//! Changing a file someone else also owns.

use std::path::Path;

use crate::{Error, Result};

/// The file's text, or `None` when there is no such file.
pub fn read(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Error::io(path, "reading")(error)),
    }
}

/// Replaces the file in one step, so no reader sees half of it.
///
/// - A link is followed: dotfiles are often kept elsewhere and linked.
/// - Permissions stay: some of these files hold credentials.
pub fn write(path: &Path, text: &str) -> Result<()> {
    let path = &std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let staging = path.with_file_name(format!(".{name}.bones-ai-new"));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(Error::io(parent, "creating"))?;
    }
    let written = std::fs::File::create(&staging)
        .and_then(|file| match std::fs::metadata(path) {
            // Before the content, which must never be more readable than it was.
            Ok(metadata) => file.set_permissions(metadata.permissions()),
            Err(_) => Ok(()),
        })
        .and_then(|()| std::fs::write(&staging, text))
        .and_then(|()| std::fs::rename(&staging, path))
        .map_err(Error::io(path, "writing"));
    if written.is_err() {
        let _ = std::fs::remove_file(&staging);
    }
    written
}
