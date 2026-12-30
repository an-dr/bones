use std::fmt;

use crate::infra::bus::SendError;

/// Why saved state could not be loaded or saved.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StateError {
    /// `persistence` did not take the call.
    Unavailable(SendError),
    /// The state could not be read or written, with the reason.
    Failed(String),
}

impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(error) => write!(f, "saved state is not available: {error:?}"),
            Self::Failed(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for StateError {}
