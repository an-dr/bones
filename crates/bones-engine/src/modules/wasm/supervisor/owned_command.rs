use bones_engine_messages::extension_control::Command;

/// Owned command queued between bus dispatch and supervisor checks.
pub enum OwnedCommand {
    Load(String),
    Unload(String),
    Reload(String),
}

impl OwnedCommand {
    /// `None` for a command this engine does not know.
    pub fn new(command: Command<'_>) -> Option<Self> {
        Some(match command {
            Command::Load(message) => Self::Load(message.extension.to_string()),
            Command::Unload(message) => Self::Unload(message.extension.to_string()),
            Command::Reload(message) => Self::Reload(message.extension.to_string()),
            _ => return None,
        })
    }
}
