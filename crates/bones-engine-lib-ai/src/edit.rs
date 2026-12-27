//! Changing a file someone else also owns.

use std::path::{Path, PathBuf};

use crate::host::{self, Host, HostErrorKind};
use crate::portable_path::{self, path_str};
use crate::{Error, Result};

/// The file's text, or `None` when there is no such file.
pub fn read(host: &dyn Host, path: &Path) -> Result<Option<String>> {
    match host::read_to_string(host, &path_str(path)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind == HostErrorKind::NotFound => Ok(None),
        Err(error) => Err(Error::host(path, "reading")(error)),
    }
}

/// Replaces the file in one step, so no reader sees half of it.
///
/// - A link is followed: dotfiles are often kept elsewhere and linked.
/// - Permissions stay: some of these files hold credentials.
pub fn write(host: &dyn Host, path: &Path, text: &str) -> Result<()> {
    let style = host.path_style();
    let raw = path_str(path);
    let resolved = host.canonicalize(&raw).unwrap_or(raw);
    let resolved_path = PathBuf::from(&resolved);
    let name = portable_path::file_name(&resolved, style).unwrap_or_default();
    let staging = portable_path::with_file_name(&resolved, &format!(".{name}.bones-ai-new"), style);
    if let Some(parent) = portable_path::parent(&resolved, style) {
        host.create_dir_all(&parent)
            .map_err(Error::host(Path::new(&parent), "creating"))?;
    }
    // Create the staging file empty and copy the target's permissions before
    // writing content, so a 0600 credential file is never briefly world-readable.
    let written = host
        .write_bytes(&staging, &[])
        .and_then(|()| host.copy_permissions(&resolved, &staging))
        .and_then(|()| host.write_bytes(&staging, text.as_bytes()))
        .and_then(|()| host.rename(&staging, &resolved))
        .map_err(Error::host(&resolved_path, "writing"));
    if written.is_err() {
        let _ = host.remove_file(&staging);
    }
    written
}
