//! Hosts Lua guests on the bus with the contract of `bones-engine-module-wasm`
//! (ADR-051): one bus endpoint per guest, the four host operations
//! (subscribe, publish, send, log), `core/lifecycle` events, a time budget and
//! quarantine, atomic reload, and ADR-042 deny-lists.

mod control;
mod guest;
mod host;

pub use bones_engine_kernel_infra::permissions::Permissions;
pub use control::{GuestRecord, GuestState, LogLine, LuaControl};
pub use host::LuaHost;

#[cfg(test)]
mod tests;
