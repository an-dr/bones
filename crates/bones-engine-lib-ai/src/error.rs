use std::fmt;
use std::path::{Path, PathBuf};

use crate::host::HostError;

pub type Result<T> = std::result::Result<T, Error>;

/// What went wrong, and at which path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub path: PathBuf,
    pub problem: String,
}

impl Error {
    pub(crate) fn new(path: &Path, problem: impl Into<String>) -> Self {
        Self {
            path: path.to_path_buf(),
            problem: problem.into(),
        }
    }

    /// For `map_err`: a host failure while `doing` something to `path`.
    pub(crate) fn host<'a>(path: &'a Path, doing: &'a str) -> impl FnOnce(HostError) -> Self + 'a {
        move |error| Self::new(path, format!("{doing} failed: {error}"))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.problem)
    }
}

impl std::error::Error for Error {}
