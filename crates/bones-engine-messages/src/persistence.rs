//! Saved state: what a part keeps across runs, through the `persistence`
//! endpoint, because an extension has no files of its own.
//!
//! - Loading and saving are direct sends of a [`Request`], answered with a
//!   [`Reply`], so the caller learns when a file cannot be read or written.
//! - The host stamps the sender, and the sender's name selects the state, so
//!   no extension can read or replace another's.

mod reply;
mod request;

pub use reply::Reply;
pub use request::Request;

/// The endpoint a [`Request`] is sent to.
pub const ENDPOINT: &str = "persistence";

#[cfg(test)]
mod tests;
