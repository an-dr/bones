use std::path::{Path, PathBuf};

use crate::{directory_link, Error, Result, Tool};

/// A folder whose subfolders are skills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillsFolder {
    path: PathBuf,
    /// Set when nothing outside this workspace may change.
    workspace: Option<PathBuf>,
}

impl SkillsFolder {
    /// The folder for `tool` of the user whose home folder is `home`.
    pub fn of_tool_in(tool: Tool, home: &Path) -> Self {
        Self {
            path: tool.skills_path(home),
            workspace: None,
        }
    }

    /// `.ai/skills` of the workspace at `root`. Holds copies only, since a
    /// link would point out of the workspace.
    pub fn of_workspace(root: &Path) -> Result<Self> {
        if !root.is_dir() {
            return Err(Error::new(root, "the workspace folder does not exist"));
        }
        Ok(Self {
            path: root.join(".ai").join("skills"),
            workspace: Some(root.to_path_buf()),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn is_in_workspace(&self) -> bool {
        self.workspace.is_some()
    }

    /// Fails when a workspace's `.ai` or `.ai/skills` is a link: a write
    /// through it would land outside the workspace.
    pub(crate) fn check(&self) -> Result<()> {
        let Some(root) = &self.workspace else {
            return Ok(());
        };
        for path in [root.join(".ai"), self.path.clone()] {
            if directory_link::is_link(&path) {
                return Err(Error::new(
                    &path,
                    "is a link, so skills would be written outside the workspace; replace it with a folder",
                ));
            }
        }
        Ok(())
    }
}
