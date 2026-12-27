use std::path::{Path, PathBuf};

use super::frontmatter::Frontmatter;
use crate::host::{self, Host};
use crate::portable_path::{self, path_str};
use crate::{Error, Result};

/// A folder with a `SKILL.md` that an AI tool loads by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    /// When an agent should use it.
    pub description: String,
    pub path: PathBuf,
    /// Names it had before, from `metadata: previous-names:` in its header.
    pub previous_names: Vec<String>,
}

impl Skill {
    /// Reads the skill in `path`. The error says what keeps a tool from
    /// loading it.
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    pub fn read(path: &Path) -> Result<Self> {
        Self::read_with(&crate::NativeHost, path)
    }

    /// [`read`](Self::read) using an explicit [`Host`].
    pub fn read_with(host: &dyn Host, path: &Path) -> Result<Self> {
        let dir_str = path_str(path);
        let file_str = portable_path::join(&dir_str, "SKILL.md", host.path_style());
        let file = PathBuf::from(&file_str);
        let text = host::read_to_string(host, &file_str).map_err(Error::host(&file, "reading"))?;
        let header = Frontmatter::parse(&text)
            .ok_or_else(|| Error::new(&file, "has no header between two --- lines"))?;
        let name = header
            .get("name")
            .ok_or_else(|| Error::new(&file, "its header has no name"))?;
        if !is_skill_name(name) {
            return Err(Error::new(
                &file,
                format!("the name '{name}' is invalid; use at most 64 lowercase letters, digits, and single hyphens"),
            ));
        }
        let folder = portable_path::file_name(&dir_str, host.path_style());
        if folder != Some(name) {
            return Err(Error::new(
                &file,
                format!("the name '{name}' differs from its folder's; make them the same"),
            ));
        }
        let description = header
            .get("description")
            .ok_or_else(|| Error::new(&file, "its header has no description"))?;
        if description.chars().count() > 1024 {
            return Err(Error::new(
                &file,
                "the description is longer than 1024 characters",
            ));
        }
        let previous_names = header
            .get("metadata.previous-names")
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_string)
            .collect();
        Ok(Self {
            name: name.to_string(),
            description: description.to_string(),
            path: path.to_path_buf(),
            previous_names,
        })
    }
}

/// The Agent Skills rule. It also keeps a name from being a path.
pub(crate) fn is_skill_name(name: &str) -> bool {
    let alphanumeric = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    (1..=64).contains(&name.len())
        && name.chars().all(|c| alphanumeric(c) || c == '-')
        && name.starts_with(alphanumeric)
        && name.ends_with(alphanumeric)
        && !name.contains("--")
}
