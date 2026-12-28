//! Snippets of Docs: Inspector

use bones_engine::game_engine::area::Areas;
use bones_engine::game_engine::inspector::Inspector;
use bones_engine::game_engine::GameEngine;

fn engine(areas: Areas) -> GameEngine {
    // guide: compose
    let engine = GameEngine::new()
        .areas(areas)
        .ui()
        .inspector(Inspector::new());
    // guide: end
    engine
}
