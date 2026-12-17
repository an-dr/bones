use std::path::{Path, PathBuf};

/// An AI coding tool that loads skills from a folder in the user's home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    pub fn is_present(self, home: &Path) -> bool {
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
        folders.iter().any(|folder| home.join(folder).is_dir())
    }

    /// The file the tool loads at the start of every session.
    pub(crate) fn instructions_path(self, home: &Path) -> PathBuf {
        let path = match self {
            Self::Antigravity => ".gemini/config/AGENTS.md",
            Self::ClaudeCode => ".claude/CLAUDE.md",
            Self::Codex => ".codex/AGENTS.md",
            Self::CopilotCli => ".copilot/copilot-instructions.md",
            Self::DeepSeekHarness => ".dsh/AGENTS.md",
        };
        with_native_separators(&home.join(path))
    }

    pub(crate) fn skills_path(self, home: &Path) -> PathBuf {
        let path = match self {
            Self::Antigravity => ".gemini/config/skills",
            Self::ClaudeCode => ".claude/skills",
            Self::Codex => ".codex/skills",
            Self::CopilotCli => ".copilot/skills",
            Self::DeepSeekHarness => ".dsh/skills",
        };
        with_native_separators(&home.join(path))
    }
}

/// The same path without the `/` that joining leaves in it on Windows, since
/// the user gets to read it.
fn with_native_separators(path: &Path) -> PathBuf {
    path.components().collect()
}
