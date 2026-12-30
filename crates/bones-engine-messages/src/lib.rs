//! Typed core-defined messages shared by native components and WASM guests.
//! The raw bus remains open and byte-oriented; this crate defines the topic
//! and wire contract only for messages owned by bones (ADR-016).
#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
// An enum that may gain variants is `#[non_exhaustive]`; a closed one says so with
// `#[expect(clippy::exhaustive_enums)]`.
#![warn(clippy::exhaustive_enums)]

#[macro_use]
mod wire_macro;

pub mod ai;
pub mod audio;
pub mod catalogue;
pub mod codec;
pub mod deployment;
pub mod extension_control;
pub mod files;
pub mod game;
pub mod game_area;
pub mod game_behaviours;
pub mod game_core;
pub mod game_effects;
pub mod game_input;
pub mod game_inspector;
pub mod game_states;
pub mod game_ui;
#[cfg(feature = "generate")]
pub mod generate;
pub mod gfx;
#[cfg(feature = "guest")]
pub mod guest;
pub mod input;
pub mod instance;
#[cfg(feature = "json")]
pub mod json;
pub mod lifecycle;
pub mod os;
pub mod persistence;
pub mod private_topic;
pub mod renderer;
pub mod tick;
pub mod tray;
pub mod ui;
pub mod web;
pub mod window;
pub mod window_manager;

/// The ABI line's version (ADR-029): what an extension is built against.
pub const ABI_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `wit/wire-format.json`: every core topic and endpoint, with its payload
/// (ADR-041).
pub const WIRE_FORMAT: &str = include_str!("../wit/wire-format.json");

/// `wit/vectors/vectors.txt`: sample messages with their exact bytes, which an
/// implementation of the wire format tests itself against.
pub const VECTORS: &str = include_str!("../wit/vectors/vectors.txt");

pub use codec::{DecodeError, EncodeError, Reader, Writer};

/// Identifies the exact bus topic belonging to a typed message.
pub trait Message {
    /// The exact bus topic this message travels on.
    const TOPIC: &'static str;
}

/// Encodes a typed message into its stable bus payload representation.
pub trait EncodeMessage: Message {
    /// The payload bytes, as Docs: Wire format specifies them.
    fn encode(&self) -> Vec<u8>;
}

/// Decodes a typed message from its bus payload without requiring ownership.
pub trait DecodeMessage<'a>: Message + Sized {
    /// Reads a payload, failing on anything the specification does not allow, including trailing bytes.
    fn decode(payload: &'a [u8]) -> Result<Self, DecodeError>;
}
