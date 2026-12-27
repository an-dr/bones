//! What a skill folder holds, as a list of files and as one digest.

use std::path::Path;

use sha2::{Digest, Sha256};

use crate::host::{EntryKind, Host};
use crate::portable_path::{self, path_str};
use crate::{Error, Result};

/// A digest of every file in `folder`, by relative path and content. Files
/// named in `ignored` directly inside `folder` do not count.
pub fn of_folder(host: &dyn Host, folder: &Path, ignored: &[&str]) -> Result<String> {
    let folder_str = path_str(folder);
    let style = host.path_style();
    let mut hasher = Sha256::new();
    for name in files(host, folder)? {
        if ignored.contains(&name.as_str()) {
            continue;
        }
        let path = portable_path::join(&folder_str, &name, style);
        let content = host
            .read_bytes(&path)
            .map_err(Error::host(Path::new(&path), "reading"))?;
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
pub fn same_content(host: &dyn Host, left: &Path, right: &Path, ignored: &[&str]) -> Result<bool> {
    let list = |folder| -> Result<Vec<String>> {
        let mut found = files(host, folder)?;
        found.retain(|file| !ignored.iter().any(|name| file == name));
        Ok(found)
    };
    let names = list(left)?;
    if names != list(right)? {
        return Ok(false);
    }
    let left_str = path_str(left);
    let right_str = path_str(right);
    let style = host.path_style();
    for name in names {
        let read = |folder: &str| {
            let path = portable_path::join(folder, &name, style);
            let content = host
                .read_bytes(&path)
                .map_err(Error::host(Path::new(&path), "reading"))?;
            Ok(without_carriage_returns(&content))
        };
        if read(&left_str)? != read(&right_str)? {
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

/// Every file under `folder`, as forward-slash relative paths in a stable order.
///
/// A link inside the folder is an error: following one could copy files that
/// are no part of the skill.
pub fn files(host: &dyn Host, folder: &Path) -> Result<Vec<String>> {
    let folder_str = path_str(folder);
    let style = host.path_style();
    let mut found = Vec::new();
    let mut pending = vec![String::new()];
    while let Some(relative) = pending.pop() {
        let path = portable_path::join(&folder_str, &relative, style);
        for entry in host
            .read_dir(&path)
            .map_err(Error::host(Path::new(&path), "listing"))?
        {
            let child = if relative.is_empty() {
                entry.name.clone()
            } else {
                format!("{relative}/{}", entry.name)
            };
            let entry_path = portable_path::join(&path, &entry.name, style);
            match entry.kind {
                EntryKind::Link => {
                    return Err(Error::new(
                        Path::new(&entry_path),
                        "is a link; a skill may hold only files and folders",
                    ));
                }
                EntryKind::Dir => pending.push(child),
                EntryKind::File => found.push(child),
            }
        }
    }
    // Sort by path component rather than raw bytes, so `scripts/a` comes
    // before `scripts-old/a` (matching PathBuf ordering in v7).
    found.sort_by(|a, b| a.split('/').cmp(b.split('/')));
    Ok(found)
}
