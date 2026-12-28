/// Why a direct send got no reply.
#[derive(Debug, PartialEq, Eq)]
pub enum SendError {
    /// No endpoint has that name.
    UnknownEndpoint,
    /// TODO: dispatch is single-threaded today, so a target is never
    /// actually busy long enough to need waiting out — this variant exists
    /// for the contract (Docs: Messaging design) but nothing currently returns it.
    /// Meaningful once dispatch can run targets concurrently.
    Timeout,
    /// The target is already waiting on this send, directly or through others.
    Cycle,
}
