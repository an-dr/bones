use std::io;
use std::path::Path;

use super::{DirEntry, EntryKind, Host, HostError, HostErrorKind, HostResult, PathStyle};

/// Native OS implementation of [`Host`], used by default on non-WASM targets.
#[derive(Debug, Clone, Copy, Default)]
pub struct NativeHost;

fn map_io(error: io::Error) -> HostError {
    let kind = match error.kind() {
        io::ErrorKind::NotFound => HostErrorKind::NotFound,
        io::ErrorKind::AlreadyExists => HostErrorKind::AlreadyExists,
        io::ErrorKind::Unsupported => HostErrorKind::Unsupported,
        _ => HostErrorKind::Io,
    };
    HostError::new(kind, error.to_string())
}

fn kind_of(file_type: std::fs::FileType) -> EntryKind {
    if file_type.is_symlink() {
        EntryKind::Link
    } else if file_type.is_dir() {
        EntryKind::Dir
    } else {
        EntryKind::File
    }
}

impl Host for NativeHost {
    fn path_style(&self) -> PathStyle {
        if cfg!(windows) {
            PathStyle::Windows
        } else {
            PathStyle::Posix
        }
    }

    fn home_dir(&self) -> Option<String> {
        dirs::home_dir().map(|path| path.to_string_lossy().into_owned())
    }

    fn stat(&self, path: &str) -> HostResult<Option<EntryKind>> {
        match std::fs::metadata(path) {
            Ok(metadata) => Ok(Some(kind_of(metadata.file_type()))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(map_io(error)),
        }
    }

    fn symlink_stat(&self, path: &str) -> HostResult<Option<EntryKind>> {
        match std::fs::symlink_metadata(path) {
            Ok(metadata) => Ok(Some(kind_of(metadata.file_type()))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(map_io(error)),
        }
    }

    fn read_bytes(&self, path: &str) -> HostResult<Vec<u8>> {
        std::fs::read(path).map_err(map_io)
    }

    fn write_bytes(&self, path: &str, content: &[u8]) -> HostResult<()> {
        std::fs::write(path, content).map_err(map_io)
    }

    fn copy_permissions(&self, from: &str, to: &str) -> HostResult<()> {
        if let Ok(metadata) = std::fs::metadata(from) {
            std::fs::set_permissions(to, metadata.permissions()).map_err(map_io)?;
        }
        Ok(())
    }

    fn create_dir_all(&self, path: &str) -> HostResult<()> {
        std::fs::create_dir_all(path).map_err(map_io)
    }

    fn read_dir(&self, path: &str) -> HostResult<Vec<DirEntry>> {
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(path).map_err(map_io)? {
            let entry = entry.map_err(map_io)?;
            let file_type = entry.file_type().map_err(map_io)?;
            entries.push(DirEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                kind: kind_of(file_type),
            });
        }
        Ok(entries)
    }

    fn remove_file(&self, path: &str) -> HostResult<()> {
        std::fs::remove_file(path).map_err(map_io)
    }

    fn remove_dir(&self, path: &str) -> HostResult<()> {
        std::fs::remove_dir(path).map_err(map_io)
    }

    fn remove_dir_all(&self, path: &str) -> HostResult<()> {
        std::fs::remove_dir_all(path).map_err(map_io)
    }

    fn rename(&self, from: &str, to: &str) -> HostResult<()> {
        std::fs::rename(from, to).map_err(map_io)
    }

    fn canonicalize(&self, path: &str) -> HostResult<String> {
        std::fs::canonicalize(path)
            .map(|resolved| resolved.to_string_lossy().into_owned())
            .map_err(map_io)
    }

    fn absolute(&self, path: &str) -> HostResult<String> {
        std::path::absolute(Path::new(path))
            .map(|resolved| resolved.to_string_lossy().into_owned())
            .map_err(map_io)
    }

    fn read_link(&self, path: &str) -> HostResult<Option<String>> {
        Ok(std::fs::read_link(path)
            .ok()
            .map(|target| target.to_string_lossy().into_owned()))
    }

    fn create_dir_link(&self, target: &str, link: &str) -> HostResult<()> {
        #[cfg(windows)]
        {
            junction::create(target, link).map_err(map_io)
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link).map_err(map_io)
        }
        #[cfg(not(any(windows, unix)))]
        {
            let _ = (target, link);
            Err(HostError::unsupported(
                "folder links are not supported on this platform",
            ))
        }
    }

    fn remove_dir_link(&self, link: &str) -> HostResult<()> {
        #[cfg(windows)]
        {
            std::fs::remove_dir(link).map_err(map_io)
        }
        #[cfg(unix)]
        {
            std::fs::remove_file(link).map_err(map_io)
        }
        #[cfg(not(any(windows, unix)))]
        {
            let _ = link;
            Err(HostError::unsupported(
                "folder links are not supported on this platform",
            ))
        }
    }
}
