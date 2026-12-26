//! Rust bindings and typed bus helpers for WASM guests.
//!
//! Enable the `guest` feature in a `wasm32-wasip2` extension. Native users of
//! the message types do not compile these bindings.

/// The raw bindings, generated from `wit/extension.wit`.
pub use bones_engine_wit::guest as bindings;

/// The lifecycle trait implemented by a Rust WASM extension.
pub use bindings::exports::bones::extension::extension_api::Guest;

/// Exports a [`Guest`] implementation as a WASM component.
pub use bindings::export;

pub mod bus;
mod inbound;

pub use inbound::Inbound;
