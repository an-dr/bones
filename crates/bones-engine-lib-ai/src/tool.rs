use std::path::{Path, PathBuf};

use crate::host::{self, Host};
use crate::portable_path::{self, path_str};

/// An AI coding tool that loads skills from a folder in the user's home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tool {
    Antigravity,
    ClaudeCode,
    Codex,
    CopilotCli,
    DeepSeekHarness,
}

impl Tool {
    pub const ALL: [Self; 5] = [
        Self::Antigravity,
        Self::ClaudeCode,
        Self::Codex,
        Self::CopilotCli,
        Self::DeepSeekHarness,
    ];

    /// The stable name used in commands and messages.
    pub fn id(self) -> &'static str {
        match self {
            Self::Antigravity => "antigravity",
            Self::ClaudeCode => "claude",
            Self::Codex => "codex",
            Self::CopilotCli => "copilot",
            Self::DeepSeekHarness => "deepseek",
        }
    }

    /// The name the tool's users know it by.
    pub fn name(self) -> &'static str {
        match self {
            Self::Antigravity => "Antigravity",
            Self::ClaudeCode => "Claude Code",
            Self::Codex => "Codex",
            Self::CopilotCli => "GitHub Copilot CLI",
            Self::DeepSeekHarness => "DeepSeek Harness",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.id() == id)
    }

    /// Whether the tool has been used by the owner of `home`: each creates its
    /// own folder on first run.
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    pub fn is_present(self, home: &Path) -> bool {
        self.is_present_with(&crate::NativeHost, home)
    }

    /// [`is_present`](Self::is_present) using an explicit [`Host`].
    pub fn is_present_with(self, host: &dyn Host, home: &Path) -> bool {
        let home_str = path_str(home);
        let style = host.path_style();
        let folders: &[&str] = match self {
            // Not `.gemini` alone, which Gemini CLI creates too.
            Self::Antigravity => &[
                ".gemini/config",
                ".gemini/antigravity",
                ".gemini/antigravity-cli",
            ],
            Self::ClaudeCode => &[".claude"],
            Self::Codex => &[".codex"],
            Self::CopilotCli => &[".copilot"],
            Self::DeepSeekHarness => &[".dsh"],
        };
        folders
            .iter()
            .any(|folder| host::is_dir(host, &portable_path::join(&home_str, folder, style)))
    }

    /// The file the tool loads at the start of every session.
    pub(crate) fn instructions_path_with(self, host: &dyn Host, home: &Path) -> PathBuf {
        let path = match self {
            Self::Antigravity => ".gemini/config/AGENTS.md",
            Self::ClaudeCode => ".claude/CLAUDE.md",
            Self::Codex => ".codex/AGENTS.md",
            Self::CopilotCli => ".copilot/copilot-instructions.md",
            Self::DeepSeekHarness => ".dsh/AGENTS.md",
        };
        PathBuf::from(portable_path::join(
            &path_str(home),
            path,
            host.path_style(),
        ))
    }

    pub(crate) fn skills_path_with(self, host: &dyn Host, home: &Path) -> PathBuf {
        let path = match self {
            Self::Antigravity => ".gemini/config/skills",
            Self::ClaudeCode => ".claude/skills",
            Self::Codex => ".codex/skills",
            Self::CopilotCli => ".copilot/skills",
            Self::DeepSeekHarness => ".dsh/skills",
        };
        PathBuf::from(portable_path::join(
            &path_str(home),
            path,
            host.path_style(),
        ))
    }
}
