//! The native code blocks of the user guide, one module per page.
//!
//! - A page shows a region of these files with
//!   `<!-- generated: snippet examples/guide/app/src/<file>#<region> -->`;
//!   `cargo xtask guide` copies the lines between `// guide: <region>` and
//!   its `// guide: end` into the page.
//! - The code around a region is whatever makes it compile: a function
//!   that takes the `logger` a snippet uses, a constant it names. A reader
//!   sees only the region, so a region reads on its own.
//! - Nothing here runs in the application; the tests that do run are the
//!   ones a page shows.

// A snippet shows what a reader writes, which is not always used here.
#![allow(dead_code, unused_variables)]

mod ai;
mod area;
mod behaviours;
mod composing;
mod concepts;
mod effects;
mod game_engine;
mod game_ui;
mod input;
mod inspector;
mod install;
mod lua;
mod native_modules;
mod permissions;
mod programs_and_folders;
mod saved_state;
mod single_instance;
mod states;
#[cfg(test)]
mod testing;
mod tray;
mod ui;
mod wasm;
mod window_manager;

// The key table of Docs: The game engine and Docs: Input actions.
// guide: bindings
const BINDINGS: &str = r#"{
    "move": {
        "left": ["A", "Left", "pad:DPadLeft", "axis:LeftX:-"],
        "right": ["D", "Right", "pad:DPadRight", "axis:LeftX:+"]
    },
    "run": ["Left Shift", "pad:West"],
    "jump": ["Space", "pad:South"],
    "dash": ["J", "pad:East"]
}"#;
// guide: end
