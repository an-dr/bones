use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{McpServer, Skill};
use crate::host::{self, Host};
use crate::portable_path::{self, path_str};
use crate::{edit, Error, Result};

/// A named set of skills and MCP servers that is installed and removed as one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plugin {
    pub name: String,
    pub version: Option<String>,
    pub description: String,
    pub skills: Vec<Skill>,
    pub servers: Vec<McpServer>,
    /// What an agent must know without reading a skill first, from an
    /// optional `instructions.md` beside the `plugin.json`.
    pub instructions: Option<String>,
    /// The folder every skill is in. `None` for a lone skill, whose
    /// neighbours are no part of the plugin.
    pub(crate) skills_path: Option<PathBuf>,
}

impl Plugin {
    /// Reads an [Agent Plugins](https://agent-plugins.org/) package, a folder
    /// with a `plugin.json`, or a single skill, a folder with a `SKILL.md`.
    /// One unreadable skill fails the whole plugin.
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    pub fn read(path: &Path) -> Result<Self> {
        Self::read_with(&crate::NativeHost, path)
    }

    /// [`read`](Self::read) using an explicit [`Host`].
    pub fn read_with(host: &dyn Host, path: &Path) -> Result<Self> {
        let style = host.path_style();
        let resolved_str = host
            .absolute(&path_str(path))
            .map_err(Error::host(path, "resolving"))?;
        let resolved = PathBuf::from(&resolved_str);
        let manifest_str = portable_path::join(&resolved_str, "plugin.json", style);
        if host::is_file(host, &manifest_str) {
            return Self::read_package(host, &resolved_str, &manifest_str);
        }
        let skill_md = portable_path::join(&resolved_str, "SKILL.md", style);
        if host::is_file(host, &skill_md) {
            let skill = Skill::read_with(host, &resolved)?;
            return Ok(Self {
                name: skill.name.clone(),
                version: None,
                description: skill.description.clone(),
                skills: vec![skill],
                servers: Vec::new(),
                instructions: None,
                skills_path: None,
            });
        }
        Err(Error::new(
            &resolved,
            "holds neither a plugin.json nor a SKILL.md",
        ))
    }

    fn read_package(host: &dyn Host, path_str: &str, manifest_str: &str) -> Result<Self> {
        let style = host.path_style();
        let path = PathBuf::from(path_str);
        let manifest = PathBuf::from(manifest_str);
        let text =
            host::read_to_string(host, manifest_str).map_err(Error::host(&manifest, "reading"))?;
        let json: Value = serde_json::from_str(&text)
            .map_err(|error| Error::new(&manifest, format!("is not valid JSON: {error}")))?;
        let field = |key: &str| json[key].as_str().map(str::to_string);
        let name = field("name")
            .filter(|name| !name.is_empty())
            .ok_or_else(|| Error::new(&manifest, "has no name"))?;

        let skills_str = portable_path::join(path_str, "skills", style);
        let skills_path = PathBuf::from(&skills_str);
        let mut skills = Vec::new();
        if host::is_dir(host, &skills_str) {
            let entries = host
                .read_dir(&skills_str)
                .map_err(Error::host(&skills_path, "listing"))?;
            for entry in entries {
                let skill_str = portable_path::join(&skills_str, &entry.name, style);
                if host::is_dir(host, &skill_str) {
                    skills.push(Skill::read_with(host, Path::new(&skill_str))?);
                }
            }
        }
        skills.sort_by(|left, right| left.name.cmp(&right.name));
        let instructions_path =
            PathBuf::from(portable_path::join(path_str, "instructions.md", style));
        Ok(Self {
            name,
            version: field("version"),
            description: field("description").unwrap_or_default(),
            skills,
            servers: McpServer::read_all(host, &path)?,
            instructions: edit::read(host, &instructions_path)?
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty()),
            skills_path: Some(skills_path),
        })
    }
}
