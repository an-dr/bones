//! `os/*`: the desktop capabilities a WASM extension cannot reach on its own.
//!
//! An extension has no OS API — no clipboard, no browser, no native file
//! dialog — because the sandbox that makes it safe to load also cuts it off
//! from the machine. This module is how it asks the trusted `os` native
//! module to act on its behalf, the same module-vs-extension trust split
//! `persistence/*` rests on.
//!
//! Each ability has a request topic of its own, so an application can grant
//! an extension the clipboard without the network.
//!
//! Every request carries a caller-chosen id, which [`Reply`] repeats. Only the
//! one who asked gets the answer: it is published on [`reply_topic`]. The
//! native module answers off the bus thread — a file dialog blocks until the
//! user chooses, which must not stall the engine — so replies arrive in
//! whatever order the work finishes, never necessarily the order asked.
//!
//! A host is free to offer only some actions: an unimplemented one answers
//! with [`Reply::error`] rather than failing to answer, so a guest never
//! waits forever on a capability this host does not have.

mod reply;
mod request;

pub use reply::{reply_topic, Reply};
pub use request::{
    ClipboardAction, ClipboardRequest, DialogAction, DialogRequest, FetchAction, FetchRequest,
    OpenAction, OpenRequest,
};

/// The bus endpoint of the OS module.
pub const ENDPOINT: &str = "os";

#[cfg(test)]
mod tests;
