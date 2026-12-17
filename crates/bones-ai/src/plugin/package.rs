use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{McpServer, Skill};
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
    pub fn read(path: &Path) -> Result<Self> {
        let path = &std::path::absolute(path).map_err(Error::io(path, "resolving"))?;
        let manifest = path.join("plugin.json");
        if manifest.is_file() {
            return Self::read_package(path, &manifest);
        }
        if path.join("SKILL.md").is_file() {
            let skill = Skill::read(path)?;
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
            path,
            "holds neither a plugin.json nor a SKILL.md",
        ))
    }

    fn read_package(path: &Path, manifest: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(manifest).map_err(Error::io(manifest, "reading"))?;
        let json: Value = serde_json::from_str(&text)
            .map_err(|error| Error::new(manifest, format!("is not valid JSON: {error}")))?;
        let field = |key: &str| json[key].as_str().map(str::to_string);
        let name = field("name")
            .filter(|name| !name.is_empty())
            .ok_or_else(|| Error::new(manifest, "has no name"))?;

        let skills_path = path.join("skills");
        let mut skills = Vec::new();
        if skills_path.is_dir() {
            let entries =
                std::fs::read_dir(&skills_path).map_err(Error::io(&skills_path, "listing"))?;
            for entry in entries {
                let skill = entry.map_err(Error::io(&skills_path, "listing"))?.path();
                if skill.is_dir() {
                    skills.push(Skill::read(&skill)?);
                }
            }
        }
        skills.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(Self {
            name,
            version: field("version"),
            description: field("description").unwrap_or_default(),
            skills,
            servers: McpServer::read_all(path)?,
            instructions: edit::read(&path.join("instructions.md"))?
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty()),
            skills_path: Some(skills_path),
        })
    }
}
