//! Links to folders, delegated to the [`Host`] implementation.
//!
//! On native Windows a link is a junction; on Unix a symlink; on hosts without
//! folder-link support, creating or removing a link reports `Unsupported`.

use std::path::{Path, PathBuf};

use crate::host::{self, Host, HostResult};
use crate::portable_path::{self, path_str};

pub fn is_link(host: &dyn Host, path: &Path) -> bool {
    host::is_link(host, &path_str(path))
}

/// Where the link at `path` points, whether or not that exists.
pub fn target(host: &dyn Host, path: &Path) -> Option<PathBuf> {
    host.read_link(&path_str(path))
        .ok()
        .flatten()
        .map(PathBuf::from)
}

pub fn create(host: &dyn Host, target: &Path, link: &Path) -> HostResult<()> {
    host.create_dir_link(&path_str(target), &path_str(link))
}

/// Removes the link and leaves what it points to.
pub fn remove(host: &dyn Host, link: &Path) -> HostResult<()> {
    host.remove_dir_link(&path_str(link))
}

/// Whether two paths name the same place, also when neither exists any more.
pub fn same_path(host: &dyn Host, left: &Path, right: &Path) -> bool {
    portable_path::same_path(host, &path_str(left), &path_str(right))
}
