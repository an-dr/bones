use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use super::{DirEntry, EntryKind, Host, HostError, HostErrorKind, HostResult, PathStyle};
use crate::portable_path;

/// In-memory [`Host`] for unit tests that proves `bones-engine-lib-ai` works
/// without touching the OS, under either POSIX or Windows path rules.
pub(crate) struct MemoryHost {
    style: PathStyle,
    home: Option<String>,
    allow_links: bool,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    dirs: BTreeSet<String>,
    files: BTreeMap<String, Vec<u8>>,
    links: BTreeMap<String, String>,
}

impl MemoryHost {
    pub(crate) fn new(style: PathStyle, home: impl Into<String>, allow_links: bool) -> Self {
        let home = home.into();
        let host = Self {
            style,
            home: Some(home.clone()),
            allow_links,
            state: Mutex::new(State::default()),
        };
        let _ = host.create_dir_all(&home);
        host
    }

    fn key(&self, path: &str) -> String {
        match self.style {
            PathStyle::Windows => {
                let unified = path.replace('\\', "/");
                let trimmed = if unified.len() > 1 {
                    unified.trim_end_matches('/')
                } else {
                    unified.as_str()
                };
                trimmed.to_lowercase()
            }
            PathStyle::Posix => {
                let trimmed = if path.len() > 1 {
                    path.trim_end_matches('/')
                } else {
                    path
                };
                trimmed.to_string()
            }
        }
    }

    fn resolve_target(&self, state: &State, key: &str) -> String {
        let mut current = key.to_string();
        for _ in 0..8 {
            if let Some(target) = state.links.get(&current) {
                current = self.key(target);
            } else {
                break;
            }
        }
        current
    }
}

impl Host for MemoryHost {
    fn path_style(&self) -> PathStyle {
        self.style
    }

    fn home_dir(&self) -> Option<String> {
        self.home.clone()
    }

    fn stat(&self, path: &str) -> HostResult<Option<EntryKind>> {
        let state = self.state.lock().unwrap();
        let key = self.resolve_target(&state, &self.key(path));
        if state.files.contains_key(&key) {
            Ok(Some(EntryKind::File))
        } else if state.dirs.contains(&key) {
            Ok(Some(EntryKind::Dir))
        } else {
            Ok(None)
        }
    }

    fn symlink_stat(&self, path: &str) -> HostResult<Option<EntryKind>> {
        let state = self.state.lock().unwrap();
        let key = self.key(path);
        if state.links.contains_key(&key) {
            Ok(Some(EntryKind::Link))
        } else if state.files.contains_key(&key) {
            Ok(Some(EntryKind::File))
        } else if state.dirs.contains(&key) {
            Ok(Some(EntryKind::Dir))
        } else {
            Ok(None)
        }
    }

    fn read_bytes(&self, path: &str) -> HostResult<Vec<u8>> {
        let state = self.state.lock().unwrap();
        let key = self.resolve_target(&state, &self.key(path));
        state
            .files
            .get(&key)
            .cloned()
            .ok_or_else(|| HostError::not_found(format!("not found: {path}")))
    }

    fn write_bytes(&self, path: &str, content: &[u8]) -> HostResult<()> {
        let mut state = self.state.lock().unwrap();
        let key = self.resolve_target(&state, &self.key(path));
        state.files.insert(key, content.to_vec());
        Ok(())
    }

    fn create_dir_all(&self, path: &str) -> HostResult<()> {
        let mut state = self.state.lock().unwrap();
        let mut current = Some(path.to_string());
        while let Some(dir) = current {
            let key = self.key(&dir);
            state.dirs.insert(key);
            current = portable_path::parent(&dir, self.style);
        }
        Ok(())
    }

    fn read_dir(&self, path: &str) -> HostResult<Vec<DirEntry>> {
        let state = self.state.lock().unwrap();
        let base = self.resolve_target(&state, &self.key(path));
        if !state.dirs.contains(&base) {
            return Err(HostError::not_found(format!("not found: {path}")));
        }
        let prefix = if base.ends_with('/') {
            base.clone()
        } else {
            format!("{base}/")
        };
        let mut entries = BTreeMap::new();
        for key in &state.dirs {
            if let Some(rest) = key.strip_prefix(&prefix) {
                if !rest.is_empty() && !rest.contains('/') {
                    entries.insert(rest.to_string(), EntryKind::Dir);
                }
            }
        }
        for key in state.files.keys() {
            if let Some(rest) = key.strip_prefix(&prefix) {
                if !rest.is_empty() && !rest.contains('/') {
                    entries.insert(rest.to_string(), EntryKind::File);
                }
            }
        }
        for key in state.links.keys() {
            if let Some(rest) = key.strip_prefix(&prefix) {
                if !rest.is_empty() && !rest.contains('/') {
                    entries.insert(rest.to_string(), EntryKind::Link);
                }
            }
        }
        Ok(entries
            .into_iter()
            .map(|(name, kind)| DirEntry { name, kind })
            .collect())
    }

    fn remove_file(&self, path: &str) -> HostResult<()> {
        let mut state = self.state.lock().unwrap();
        let key = self.key(path);
        if state.files.remove(&key).is_some() {
            Ok(())
        } else {
            Err(HostError::not_found(format!("not found: {path}")))
        }
    }

    fn remove_dir(&self, path: &str) -> HostResult<()> {
        let mut state = self.state.lock().unwrap();
        let key = self.key(path);
        if !state.dirs.contains(&key) {
            return Err(HostError::not_found(format!("not found: {path}")));
        }
        let prefix = format!("{key}/");
        let non_empty = state.dirs.iter().any(|k| k.starts_with(&prefix))
            || state.files.keys().any(|k| k.starts_with(&prefix))
            || state.links.keys().any(|k| k.starts_with(&prefix));
        if non_empty {
            return Err(HostError::new(HostErrorKind::Io, "directory not empty"));
        }
        state.dirs.remove(&key);
        Ok(())
    }

    fn remove_dir_all(&self, path: &str) -> HostResult<()> {
        let mut state = self.state.lock().unwrap();
        let key = self.key(path);
        let prefix = format!("{key}/");
        state.dirs.retain(|k| k != &key && !k.starts_with(&prefix));
        state
            .files
            .retain(|k, _| k != &key && !k.starts_with(&prefix));
        state
            .links
            .retain(|k, _| k != &key && !k.starts_with(&prefix));
        Ok(())
    }

    fn rename(&self, from: &str, to: &str) -> HostResult<()> {
        let mut state = self.state.lock().unwrap();
        let from_key = self.key(from);
        let to_key = self.key(to);
        if let Some(bytes) = state.files.remove(&from_key) {
            state.files.insert(to_key, bytes);
            return Ok(());
        }
        if let Some(target) = state.links.remove(&from_key) {
            state.links.insert(to_key, target);
            return Ok(());
        }
        if state.dirs.contains(&from_key) {
            let from_prefix = format!("{from_key}/");
            let to_prefix = format!("{to_key}/");
            let moved_dirs: Vec<String> = state
                .dirs
                .iter()
                .filter(|k| *k == &from_key || k.starts_with(&from_prefix))
                .cloned()
                .collect();
            for k in moved_dirs {
                state.dirs.remove(&k);
                let new_k = if k == from_key {
                    to_key.clone()
                } else {
                    format!("{to_prefix}{}", &k[from_prefix.len()..])
                };
                state.dirs.insert(new_k);
            }
            let moved_files: Vec<(String, Vec<u8>)> = state
                .files
                .iter()
                .filter(|(k, _)| k.starts_with(&from_prefix))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            for (k, v) in moved_files {
                state.files.remove(&k);
                state
                    .files
                    .insert(format!("{to_prefix}{}", &k[from_prefix.len()..]), v);
            }
            return Ok(());
        }
        Err(HostError::not_found(format!("not found: {from}")))
    }

    fn canonicalize(&self, path: &str) -> HostResult<String> {
        let state = self.state.lock().unwrap();
        let key = self.resolve_target(&state, &self.key(path));
        if state.files.contains_key(&key) || state.dirs.contains(&key) {
            Ok(portable_path::normalize_separators(&key, self.style))
        } else {
            Err(HostError::not_found(format!("not found: {path}")))
        }
    }

    fn absolute(&self, path: &str) -> HostResult<String> {
        Ok(portable_path::normalize_separators(path, self.style))
    }

    fn read_link(&self, path: &str) -> HostResult<Option<String>> {
        if !self.allow_links {
            return Ok(None);
        }
        let state = self.state.lock().unwrap();
        Ok(state.links.get(&self.key(path)).cloned())
    }

    fn create_dir_link(&self, target: &str, link: &str) -> HostResult<()> {
        if !self.allow_links {
            return Err(HostError::unsupported(
                "folder links are not supported by this host; use copy instead",
            ));
        }
        let mut state = self.state.lock().unwrap();
        state.links.insert(self.key(link), target.to_string());
        Ok(())
    }

    fn remove_dir_link(&self, link: &str) -> HostResult<()> {
        if !self.allow_links {
            return Err(HostError::unsupported(
                "folder links are not supported by this host",
            ));
        }
        let mut state = self.state.lock().unwrap();
        if state.links.remove(&self.key(link)).is_some() {
            Ok(())
        } else {
            Err(HostError::not_found(format!("not found: {link}")))
        }
    }
}
