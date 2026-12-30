#[derive(Debug, PartialEq, Eq)]
/// A malformed core-defined message payload.
#[non_exhaustive]
pub enum DecodeError {
    /// The payload ended before a complete field could be read.
    Truncated,
    /// A fixed-shape message contained bytes after its final field.
    TrailingBytes,
    /// A tagged enum contained a value not defined by its message contract.
    InvalidTag {
        /// The message or union whose tag was read.
        message: &'static str,
        /// The tag value that was read.
        tag: u8,
    },
    /// A string field was not valid UTF-8.
    InvalidUtf8,
    /// A nested structure exceeded its message's depth limit.
    TooDeep,
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecodeError::Truncated => write!(f, "payload ended before an expected field"),
            DecodeError::TrailingBytes => write!(f, "payload has bytes left after decoding"),
            DecodeError::InvalidTag { message, tag } => write!(f, "unknown {message} tag {tag}"),
            DecodeError::InvalidUtf8 => write!(f, "payload contains invalid UTF-8"),
            DecodeError::TooDeep => write!(f, "payload nests deeper than its limit"),
        }
    }
}

impl std::error::Error for DecodeError {}
