//! The `os` native module: desktop capabilities on behalf of a sandboxed guest.
//!
//! An extension has no clipboard, no browser and no file dialog, because the
//! sandbox that makes it safe to load also cuts it off from the machine. This
//! module is the trusted side of that split: it subscribes to one topic
//! for each ability (`os/clipboard`, `os/open`, `os/dialog`, `os/fetch`),
//! performs the action, and answers the one who asked on
//! `os/<name>/reply`.
//!
//! Work runs on at most 16 concurrent request threads, with no waiting queue. A file dialog blocks until the
//! user chooses, and a fetch until the remote answers; neither may stall the
//! engine, so replies arrive when the work finishes rather than in the order
//! asked. The request ID tells a caller which of its requests was answered.
//!
//! [`OsBackend`] is the seam. The module owns the bus protocol and nothing
//! else, so a host or a test can use a backend that opens no dialogs.

mod os_backend;
mod os_module;
mod system_os_backend;

pub use os_backend::OsBackend;
pub use os_module::OsModule;
pub use system_os_backend::SystemOsBackend;

#[cfg(test)]
mod tests;
