//! The guest code blocks of the user guide.
//!
//! - lib.rs is the smallest extension, from Docs: WASM extensions.
//! - Every other module holds one page's fragments, each in a function of
//!   its own; a page shows a region with
//!   `<!-- generated: snippet examples/guide/guest/src/<file>#<region> -->`.
//! - A fragment is what a reader writes inside `init`, `on_tick`, or
//!   `on_message`, so it reads on its own; the function around it only
//!   gives it the names it uses.

// A fragment shows what a reader writes, which is not always used here.
#![allow(dead_code, unused_variables)]

mod ai;
mod area;
mod audio;
mod effects;
mod game_core;
mod game_ui;
mod install;
mod os;
mod saved_state;
mod states;
mod tray;
mod ui;
mod web;

// guide: minimal
use bones_engine_messages::guest::{bus, Guest};
use bones_engine_messages::tick::Tick;

struct Extension;

impl Guest for Extension {
    fn init() {
        bus::subscribe::<Tick>(); // on_tick runs only when subscribed
    }

    fn on_tick(_dt: f32) {
        // runs every frame
    }

    fn on_message(_topic: String, _sender: String, _payload: Vec<u8>) -> Option<Vec<u8>> {
        None
    }

    fn shutdown() {}
}

bones_engine_messages::guest::export!(Extension);
// guide: end
