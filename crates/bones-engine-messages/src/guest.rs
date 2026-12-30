//! Rust bindings and typed bus helpers for WASM guests.
//!
//! Enable the `guest` feature in a `wasm32-wasip2` extension. Native users of
//! the message types do not compile these bindings.

/// The raw bindings, generated from `wit/extension.wit`.
///
/// The host's `wasmtime` bindings are generated with the engine, so a
/// `wasmtime` upgrade never moves the ABI line.
#[allow(missing_docs, clippy::exhaustive_enums)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit/extension.wit",
        world: "extension",
        pub_export_macro: true,
        default_bindings_module: "bones_engine_messages::guest::bindings",
    });
}

/// The lifecycle trait implemented by a Rust WASM extension.
pub use bindings::exports::bones::extension::extension_api::Guest;

/// Exports a [`Guest`] implementation as a WASM component.
pub use bindings::export;

pub mod bus;
mod inbound;
mod state_error;

pub use inbound::Inbound;
