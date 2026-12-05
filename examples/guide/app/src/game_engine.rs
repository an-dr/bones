//! docs/user-guide/game-engine/index.md

use bones_kernel::area::Areas;
use bones_kernel::game_engine::GameEngine;
use bones_kernel::input_actions::InputActions;
use bones_kernel::inspector::Inspector;
use bones_kernel::states::States;
use bones_kernel::Kernel;

use crate::BINDINGS;

fn platformer() -> Result<(), Box<dyn std::error::Error>> {
    // guide: platformer
    let areas = Areas::new("examples/platformer/areas").start("hills");
    let engine = GameEngine::new()
        .actions(InputActions::new(BINDINGS)?)
        .areas(areas);
    Kernel::new()
        .window("Platformer", 1280, 720)
        .game_engine(engine)
        .run()?;
    // guide: end
    Ok(())
}

fn parts() -> Result<GameEngine, String> {
    // guide: parts
    let engine = GameEngine::new()
        .states(States::new().controller("session")) // menu, play, pause
        .actions(InputActions::new(BINDINGS)?) // named input actions
        .effects() // fades and particles
        .areas(Areas::new("areas")) // areas, and gameplay with them
        .ui() // menus and HUDs
        .inspector(Inspector::new()); // look inside, in development

    // guide: end
    Ok(engine)
}

fn component() -> Result<GameEngine, String> {
    // guide: component
    #[derive(serde::Deserialize)]
    struct Stamina {
        max: f32,
    }

    let engine = GameEngine::new().register_component::<Stamina>("stamina")?;
    // guide: end
    Ok(engine)
}
