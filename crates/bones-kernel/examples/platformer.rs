//! A platformer made of data: an area with gravity and a player built from
//! behaviour components, plus a table of keys. No game code moves anything.
//!
//! Run with:
//! `cargo run -p bones-kernel --example platformer --features area,game-input,devtools`

use bones_kernel::area::Areas;
use bones_kernel::game_engine::GameEngine;
use bones_kernel::input_actions::InputActions;
use bones_kernel::Kernel;

const BINDINGS: &str = r#"{
    "move_left": ["A", "Left", "pad:DPadLeft", "axis:LeftX:-"],
    "move_right": ["D", "Right", "pad:DPadRight", "axis:LeftX:+"],
    "run": ["Left Shift", "pad:West"],
    "jump": ["Space", "pad:South"],
    "dash": ["J", "pad:East"]
}"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let areas = Areas::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/platformer/areas"
    ))
    .start("hills");
    let engine = GameEngine::new()
        .actions(InputActions::new(BINDINGS)?)
        .areas(areas);
    Kernel::new()
        .window("Platformer", 1280, 720)
        // Both stay off unless the variables are set: headless captures.
        .offscreen_from_env("BONES_OFFSCREEN")
        .devtools_from_env("BONES_DEVTOOLS_PORT")
        .game_engine(engine)
        .run()?;
    Ok(())
}
