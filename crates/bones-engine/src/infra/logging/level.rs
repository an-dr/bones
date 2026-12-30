/// Log severity. Ordering is not meaningful; sinks may filter as they see fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(clippy::exhaustive_enums)]
pub enum Level {
    /// Detail for finding a fault.
    Debug,
    /// Normal progress.
    Info,
    /// Something wrong that the engine works around.
    Warn,
    /// Something that failed.
    Error,
}

impl Level {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }
}
