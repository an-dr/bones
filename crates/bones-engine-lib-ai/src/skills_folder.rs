use std::path::{Path, PathBuf};

use crate::host::{self, Host};
use crate::portable_path::{self, path_str};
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
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    pub fn of_tool_in(tool: Tool, home: &Path) -> Self {
        Self::of_tool_in_with(&crate::NativeHost, tool, home)
    }

    /// [`of_tool_in`](Self::of_tool_in) using an explicit [`Host`].
    pub fn of_tool_in_with(host: &dyn Host, tool: Tool, home: &Path) -> Self {
        Self {
            path: tool.skills_path_with(host, home),
            workspace: None,
        }
    }

    /// `.ai/skills` of the workspace at `root`. Holds copies only, since a
    /// link would point out of the workspace.
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    pub fn of_workspace(root: &Path) -> Result<Self> {
        Self::of_workspace_with(&crate::NativeHost, root)
    }

    /// [`of_workspace`](Self::of_workspace) using an explicit [`Host`].
    pub fn of_workspace_with(host: &dyn Host, root: &Path) -> Result<Self> {
        let root_str = path_str(root);
        if !host::is_dir(host, &root_str) {
            return Err(Error::new(root, "the workspace folder does not exist"));
        }
        Ok(Self {
            path: PathBuf::from(portable_path::join(
                &root_str,
                ".ai/skills",
                host.path_style(),
            )),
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
    pub(crate) fn check(&self, host: &dyn Host) -> Result<()> {
        let Some(root) = &self.workspace else {
            return Ok(());
        };
        let ai_dir = PathBuf::from(portable_path::join(
            &path_str(root),
            ".ai",
            host.path_style(),
        ));
        for path in [ai_dir, self.path.clone()] {
            if directory_link::is_link(host, &path) {
                return Err(Error::new(
                    &path,
                    "is a link, so skills would be written outside the workspace; replace it with a folder",
                ));
            }
        }
        Ok(())
    }
}
