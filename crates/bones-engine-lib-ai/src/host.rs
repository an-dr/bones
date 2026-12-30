//! System interface for portable execution (ADR-071).
//!
//! All filesystem, home-folder, and folder-link access goes through [`Host`],
//! so the same logic links natively via [`NativeHost`] and compiles to
//! `wasm32-wasip2` without touching the OS directly.

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod native;
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use native::NativeHost;

#[cfg(test)]
pub(crate) mod memory;
#[cfg(test)]
mod tests;

use std::fmt;

/// Path conventions of the host operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(clippy::exhaustive_enums)]
pub enum PathStyle {
    Posix,
    Windows,
}

/// Kind of a filesystem entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EntryKind {
    File,
    Dir,
    Link,
}

/// One entry returned by [`Host::read_dir`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    pub name: String,
    pub kind: EntryKind,
}

/// Coarse category of a host I/O error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum HostErrorKind {
    NotFound,
    AlreadyExists,
    Unsupported,
    Io,
}

/// Error returned by a [`Host`] operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostError {
    pub kind: HostErrorKind,
    pub message: String,
}

impl HostError {
    pub fn new(kind: HostErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::new(HostErrorKind::Unsupported, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(HostErrorKind::NotFound, message)
    }
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for HostError {}

pub type HostResult<T> = std::result::Result<T, HostError>;

/// What a host provides so `bones-engine-lib-ai` can run natively or in WASM.
///
/// Folder links are an optional capability: the default implementations report
/// [`HostErrorKind::Unsupported`], while copying works on every host.
pub trait Host: Send + Sync {
    fn path_style(&self) -> PathStyle;

    fn home_dir(&self) -> Option<String>;

    /// Metadata following links; `Ok(None)` when the path does not exist.
    fn stat(&self, path: &str) -> HostResult<Option<EntryKind>>;

    /// Metadata without following links; `Ok(None)` when the path does not exist.
    fn symlink_stat(&self, path: &str) -> HostResult<Option<EntryKind>>;

    fn read_bytes(&self, path: &str) -> HostResult<Vec<u8>>;

    fn write_bytes(&self, path: &str, content: &[u8]) -> HostResult<()>;

    /// Copies permissions from `from` to `to` when both exist and the host
    /// supports file permissions. Hosts without permissions leave it as a no-op.
    fn copy_permissions(&self, _from: &str, _to: &str) -> HostResult<()> {
        Ok(())
    }

    fn create_dir_all(&self, path: &str) -> HostResult<()>;

    /// Lists entries directly inside `path` without following links.
    fn read_dir(&self, path: &str) -> HostResult<Vec<DirEntry>>;

    fn remove_file(&self, path: &str) -> HostResult<()>;

    fn remove_dir(&self, path: &str) -> HostResult<()>;

    fn remove_dir_all(&self, path: &str) -> HostResult<()>;

    fn rename(&self, from: &str, to: &str) -> HostResult<()>;

    fn canonicalize(&self, path: &str) -> HostResult<String>;

    fn absolute(&self, path: &str) -> HostResult<String>;

    /// Where the link at `path` points, or `Ok(None)` when `path` is not a link
    /// or the host does not support folder links.
    fn read_link(&self, _path: &str) -> HostResult<Option<String>> {
        Ok(None)
    }

    /// Creates a folder link (junction on Windows, symlink on Unix).
    fn create_dir_link(&self, _target: &str, _link: &str) -> HostResult<()> {
        Err(HostError::unsupported(
            "folder links are not supported by this host; use copy instead",
        ))
    }

    /// Removes a folder link without removing its target.
    fn remove_dir_link(&self, _link: &str) -> HostResult<()> {
        Err(HostError::unsupported(
            "folder links are not supported by this host",
        ))
    }
}

pub(crate) fn exists(host: &dyn Host, path: &str) -> bool {
    matches!(host.stat(path), Ok(Some(_)))
}

pub(crate) fn is_dir(host: &dyn Host, path: &str) -> bool {
    matches!(host.stat(path), Ok(Some(EntryKind::Dir)))
}

pub(crate) fn is_file(host: &dyn Host, path: &str) -> bool {
    matches!(host.stat(path), Ok(Some(EntryKind::File)))
}

pub(crate) fn is_link(host: &dyn Host, path: &str) -> bool {
    matches!(host.symlink_stat(path), Ok(Some(EntryKind::Link)))
}

pub(crate) fn symlink_exists(host: &dyn Host, path: &str) -> bool {
    matches!(host.symlink_stat(path), Ok(Some(_)))
}

pub(crate) fn read_to_string(host: &dyn Host, path: &str) -> HostResult<String> {
    let bytes = host.read_bytes(path)?;
    String::from_utf8(bytes).map_err(|error| HostError::new(HostErrorKind::Io, error.to_string()))
}
