/// Why a direct send got no reply (ADR-088).
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SendError {
    /// No endpoint has that name.
    UnknownEndpoint,
    /// The target is already waiting on this send, directly or through others.
    Cycle,
}
