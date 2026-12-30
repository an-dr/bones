//! Hosts Lua guests on the bus with the contract of the `wasm` module
//! (ADR-051): one bus endpoint per guest, the four host operations
//! (subscribe, publish, send, log), `core/lifecycle` events, a time budget and
//! quarantine, atomic reload, and the permissions of every guest.

mod control;
mod guest;
mod host;

pub use crate::infra::permissions::Permissions;
pub use control::{GuestRecord, GuestState, LogLine, LuaControl};
pub use host::LuaHost;

#[cfg(test)]
mod tests;
