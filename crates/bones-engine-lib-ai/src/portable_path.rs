//! Path operations that respect [`PathStyle::Windows`] even when compiled for
//! `wasm32-wasip2`, where `std::path::Path` assumes POSIX semantics (ADR-071).

use std::path::Path;

use crate::host::{Host, PathStyle};

pub(crate) fn path_str(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

pub(crate) fn separator(style: PathStyle) -> char {
    match style {
        PathStyle::Posix => '/',
        PathStyle::Windows => '\\',
    }
}

/// Normalizes separators in `path` to match `style`.
pub(crate) fn normalize_separators(path: &str, style: PathStyle) -> String {
    match style {
        PathStyle::Posix => path.to_string(),
        PathStyle::Windows => path.replace('/', "\\"),
    }
}

/// Joins `child` onto `base` using `style`'s separator.
pub(crate) fn join(base: &str, child: &str, style: PathStyle) -> String {
    if child.is_empty() {
        return normalize_separators(base, style);
    }
    let sep = separator(style);
    let clean_child = normalize_separators(child, style);
    let clean_child = clean_child.trim_start_matches(['/', '\\']);
    if clean_child.is_empty() {
        return normalize_separators(base, style);
    }
    let clean_base = normalize_separators(base, style);
    if clean_base.is_empty() {
        return clean_child.to_string();
    }
    if clean_base.ends_with('/') || clean_base.ends_with('\\') {
        format!("{clean_base}{clean_child}")
    } else {
        format!("{clean_base}{sep}{clean_child}")
    }
}

/// Parent folder of `path`, respecting `style`'s separator rules.
pub(crate) fn parent(path: &str, style: PathStyle) -> Option<String> {
    let trimmed = strip_trailing_seps(path, style);
    if trimmed.is_empty() || is_root(trimmed, style) {
        return None;
    }
    let idx = last_sep(trimmed, style)?;
    if idx == 0 {
        return Some(trimmed[..1].to_string());
    }
    let prefix = &trimmed[..idx];
    if style == PathStyle::Windows && is_windows_drive_prefix(prefix) {
        let sep = trimmed.as_bytes()[idx] as char;
        return Some(format!("{prefix}{sep}"));
    }
    Some(prefix.to_string())
}

/// Final component of `path`, respecting `style`'s separator rules.
pub(crate) fn file_name(path: &str, style: PathStyle) -> Option<&str> {
    let trimmed = strip_trailing_seps(path, style);
    if trimmed.is_empty() || is_root(trimmed, style) {
        return None;
    }
    let name = match last_sep(trimmed, style) {
        Some(idx) => &trimmed[idx + 1..],
        None => trimmed,
    };
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// File extension of `path`, without the leading dot.
pub(crate) fn extension(path: &str, style: PathStyle) -> Option<&str> {
    let name = file_name(path, style)?;
    let (stem, ext) = name.rsplit_once('.')?;
    if stem.is_empty() || ext.is_empty() {
        None
    } else {
        Some(ext)
    }
}

/// Replaces the final component of `path` with `name`.
pub(crate) fn with_file_name(path: &str, name: &str, style: PathStyle) -> String {
    match parent(path, style) {
        Some(dir) => join(&dir, name, style),
        None => name.to_string(),
    }
}

/// Whether two paths name the same place, also when neither exists any more.
pub(crate) fn same_path(host: &dyn Host, left: &str, right: &str) -> bool {
    comparable(host, left) == comparable(host, right)
}

/// Whether `candidate` is inside `root` (or equal to it), after resolving both.
pub(crate) fn is_inside(host: &dyn Host, root: &str, candidate: &str) -> bool {
    let Ok(resolved_root) = host.canonicalize(root) else {
        return false;
    };
    let Ok(resolved_candidate) = host.canonicalize(candidate) else {
        return false;
    };
    let root_norm = canonical_key(&resolved_root, host.path_style());
    let cand_norm = canonical_key(&resolved_candidate, host.path_style());
    if cand_norm == root_norm {
        return true;
    }
    let prefix = if root_norm.ends_with('/') {
        root_norm
    } else {
        format!("{root_norm}/")
    };
    cand_norm.starts_with(&prefix)
}

fn comparable(host: &dyn Host, path: &str) -> String {
    let style = host.path_style();
    let resolved = host.canonicalize(path).ok().or_else(|| {
        let dir = parent(path, style)?;
        let name = file_name(path, style)?;
        let canonical_dir = host.canonicalize(&dir).ok()?;
        Some(join(&canonical_dir, name, style))
    });
    let resolved = resolved.unwrap_or_else(|| path.to_string());
    canonical_key(&resolved, style)
}

fn canonical_key(path: &str, style: PathStyle) -> String {
    match style {
        PathStyle::Windows => {
            let stripped = path.strip_prefix(r"\\?\").unwrap_or(path);
            let unified = stripped.replace('\\', "/");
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

fn last_sep(path: &str, style: PathStyle) -> Option<usize> {
    match style {
        PathStyle::Windows => path.rfind(['/', '\\']),
        PathStyle::Posix => path.rfind('/'),
    }
}

fn is_windows_drive_prefix(prefix: &str) -> bool {
    let bare = prefix.strip_prefix(r"\\?\").unwrap_or(prefix);
    let bytes = bare.as_bytes();
    bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

fn strip_trailing_seps(path: &str, style: PathStyle) -> &str {
    if is_root(path, style) {
        return path;
    }
    let trimmed = match style {
        PathStyle::Windows => path.trim_end_matches(['/', '\\']),
        PathStyle::Posix => path.trim_end_matches('/'),
    };
    if trimmed.is_empty() && !path.is_empty() {
        &path[..1]
    } else {
        trimmed
    }
}

fn is_root(path: &str, style: PathStyle) -> bool {
    match style {
        PathStyle::Posix => path == "/",
        PathStyle::Windows => {
            if path == "/" || path == "\\" {
                return true;
            }
            let bare = path.strip_prefix(r"\\?\").unwrap_or(path);
            let bytes = bare.as_bytes();
            bytes.len() == 3
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && (bytes[2] == b'\\' || bytes[2] == b'/')
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_paths_work_identically_on_every_target() {
        let base = r"C:\Users\me";
        let skills = join(base, ".gemini/config/skills", PathStyle::Windows);
        assert_eq!(skills, r"C:\Users\me\.gemini\config\skills");
        assert_eq!(file_name(&skills, PathStyle::Windows), Some("skills"));
        assert_eq!(
            parent(&skills, PathStyle::Windows).as_deref(),
            Some(r"C:\Users\me\.gemini\config")
        );
        assert_eq!(
            with_file_name(&skills, ".skills.bones-ai-new", PathStyle::Windows),
            r"C:\Users\me\.gemini\config\.skills.bones-ai-new"
        );
        assert_eq!(
            extension(r"C:\Users\me\.codex\config.toml", PathStyle::Windows),
            Some("toml")
        );
        assert_eq!(
            parent(r"C:\Users", PathStyle::Windows).as_deref(),
            Some(r"C:\")
        );
        assert_eq!(parent(r"C:\", PathStyle::Windows), None);
        assert_eq!(
            parent(r"\\?\D:\file.txt", PathStyle::Windows).as_deref(),
            Some(r"\\?\D:\")
        );
        assert_eq!(parent(r"\\?\D:\", PathStyle::Windows), None);
    }

    #[test]
    fn posix_paths_treat_backslash_as_a_literal_filename_character() {
        let base = "/home/me";
        let skills = join(base, ".claude/skills", PathStyle::Posix);
        assert_eq!(skills, "/home/me/.claude/skills");
        assert_eq!(file_name(&skills, PathStyle::Posix), Some("skills"));
        assert_eq!(
            parent(&skills, PathStyle::Posix).as_deref(),
            Some("/home/me/.claude")
        );
        assert_eq!(parent("/home", PathStyle::Posix).as_deref(), Some("/"));
        assert_eq!(parent("/", PathStyle::Posix), None);
        assert_eq!(file_name(r"/tmp/w\x", PathStyle::Posix), Some(r"w\x"));
        assert_eq!(
            parent(r"/tmp/w\x", PathStyle::Posix).as_deref(),
            Some("/tmp")
        );
        assert_ne!(
            canonical_key(r"/tmp/w\x", PathStyle::Posix),
            canonical_key("/tmp/w/x", PathStyle::Posix)
        );
    }

    #[test]
    fn canonical_key_handles_windows_verbatim_and_case() {
        assert_eq!(
            canonical_key(r"\\?\C:\Users\Me\Skills\", PathStyle::Windows),
            canonical_key(r"c:/users/me/skills", PathStyle::Windows)
        );
    }
}
