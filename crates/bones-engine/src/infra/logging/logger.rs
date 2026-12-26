use std::sync::Arc;

use crate::infra::logging::{Level, LogSink, StdoutSink, TeeSink};

/// Cheap to clone; every component that logs holds one of these.
#[derive(Clone)]
pub struct Logger {
    sink: Arc<dyn LogSink>,
}

impl Logger {
    /// A logger that writes to `sink`.
    pub fn new(sink: Arc<dyn LogSink>) -> Self {
        Self { sink }
    }

    /// A logger writing everywhere this one does, and to `other` as well.
    pub fn tee(&self, other: Arc<dyn LogSink>) -> Logger {
        Logger::new(Arc::new(TeeSink::new(self.sink.clone(), other)))
    }

    /// Writes one line at `level`; `category` names the part that logs it.
    pub fn log(&self, level: Level, category: &str, message: &str) {
        self.sink.log(level, category, message);
    }

    /// Writes a [`Level::Debug`] line.
    pub fn debug(&self, category: &str, message: &str) {
        self.log(Level::Debug, category, message);
    }

    /// Writes a [`Level::Info`] line.
    pub fn info(&self, category: &str, message: &str) {
        self.log(Level::Info, category, message);
    }

    /// Writes a [`Level::Warn`] line.
    pub fn warn(&self, category: &str, message: &str) {
        self.log(Level::Warn, category, message);
    }

    /// Writes a [`Level::Error`] line.
    pub fn error(&self, category: &str, message: &str) {
        self.log(Level::Error, category, message);
    }
}

impl Default for Logger {
    fn default() -> Self {
        Self::new(Arc::new(StdoutSink))
    }
}
