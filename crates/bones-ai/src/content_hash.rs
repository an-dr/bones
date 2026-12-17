//! What a skill folder holds, as a list of files and as one digest.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::{Error, Result};

/// A digest of every file in `folder`, by relative path and content. Files
/// named in `ignored` directly inside `folder` do not count.
pub fn of_folder(folder: &Path, ignored: &[&str]) -> Result<String> {
    let mut hasher = Sha256::new();
    for file in files(folder)? {
        // Forward slashes, so a digest means the same on every platform.
        let name = file
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        if ignored.contains(&name.as_str()) {
            continue;
        }
        let path = folder.join(&file);
        let content = std::fs::read(&path).map_err(Error::io(&path, "reading"))?;
        // Lengths first, so no two different folders feed the same bytes.
        hasher.update((name.len() as u64).to_le_bytes());
        hasher.update(name.as_bytes());
        hasher.update((content.len() as u64).to_le_bytes());
        hasher.update(&content);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Whether two folders hold the same files, apart from those named in `ignored`
/// directly inside them. Line endings do not count: Git changes them on checkout.
pub fn same_content(left: &Path, right: &Path, ignored: &[&str]) -> Result<bool> {
    let list = |folder| -> Result<Vec<PathBuf>> {
        let mut found = files(folder)?;
        found.retain(|file| !ignored.iter().any(|name| file == Path::new(name)));
        Ok(found)
    };
    let names = list(left)?;
    if names != list(right)? {
        return Ok(false);
    }
    for name in names {
        let read = |folder: &Path| {
            let path = folder.join(&name);
            let content = std::fs::read(&path).map_err(Error::io(&path, "reading"))?;
            Ok(without_carriage_returns(&content))
        };
        if read(left)? != read(right)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn without_carriage_returns(content: &[u8]) -> Vec<u8> {
    let next = content.iter().skip(1).chain([&0]);
    let pairs = content.iter().zip(next);
    pairs
        .filter(|pair| *pair != (&b'\r', &b'\n'))
        .map(|(byte, _)| *byte)
        .collect()
}

/// Every file under `folder`, relative to it, in a stable order.
///
/// A link inside the folder is an error: following one could copy files that
/// are no part of the skill.
pub fn files(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        let path = folder.join(&relative);
        for entry in std::fs::read_dir(&path).map_err(Error::io(&path, "listing"))? {
            let entry = entry.map_err(Error::io(&path, "listing"))?;
            let kind = entry
                .file_type()
                .map_err(Error::io(&entry.path(), "reading"))?;
            let child = relative.join(entry.file_name());
            if kind.is_symlink() {
                return Err(Error::new(
                    &entry.path(),
                    "is a link; a skill may hold only files and folders",
                ));
            } else if kind.is_dir() {
                pending.push(child);
            } else {
                found.push(child);
            }
        }
    }
    found.sort();
    Ok(found)
}
