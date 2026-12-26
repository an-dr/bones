//! docs/user-guide/game-engine/inspector.md

use bones_engine::area::Areas;
use bones_engine::game_engine::GameEngine;
use bones_engine::inspector::Inspector;

fn engine(areas: Areas) -> GameEngine {
    // guide: compose
    let engine = GameEngine::new()
        .areas(areas)
        .ui()
        .inspector(Inspector::new());
    // guide: end
    engine
}
