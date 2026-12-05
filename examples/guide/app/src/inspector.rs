//! docs/user-guide/game-engine/inspector.md

use bones_kernel::area::Areas;
use bones_kernel::game_engine::GameEngine;
use bones_kernel::inspector::Inspector;

fn engine(areas: Areas) -> GameEngine {
    // guide: compose
    let engine = GameEngine::new()
        .areas(areas)
        .ui()
        .inspector(Inspector::new());
    // guide: end
    engine
}
