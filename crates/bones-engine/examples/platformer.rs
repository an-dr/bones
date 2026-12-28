//! A platformer made of data: an area with gravity and a player built from
//! behaviour components, plus a table of keys. No game code moves anything.
//!
//! Run with:
//! `cargo run -p bones-engine --example platformer --features game-area,game-input,devtools`
//! and add `-- duo` for two players on two gamepads.

use bones_engine::game_engine::area::Areas;
use bones_engine::game_engine::input::InputActions;
use bones_engine::game_engine::GameEngine;
use bones_engine::Kernel;

const BINDINGS: &str = r#"{
    "move": {
        "left": ["A", "Left", "pad:DPadLeft", "axis:LeftX:-"],
        "right": ["D", "Right", "pad:DPadRight", "axis:LeftX:+"]
    },
    "run": ["Left Shift", "pad:West"],
    "jump": ["Space", "pad:South"],
    "dash": ["J", "pad:East"]
}"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let duo = std::env::args().any(|arg| arg == "duo");
    let areas = Areas::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/platformer/areas"
    ))
    .start(if duo { "duo" } else { "hills" });
    let mut actions = InputActions::new(BINDINGS)?;
    if duo {
        actions = actions
            .player(1, r#"{"device": "pad:1"}"#)?
            .player(2, r#"{"device": "pad:2"}"#)?;
    }
    let engine = GameEngine::new().actions(actions).areas(areas);
    Kernel::new()
        .window("Platformer", 1280, 720)
        // Both stay off unless the variables are set: headless captures.
        .offscreen_from_env("BONES_OFFSCREEN")
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .game_engine(engine)
        .run()?;
    Ok(())
}
