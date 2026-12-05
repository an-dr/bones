//! docs/user-guide/game-engine/effects.md

use bones_kernel::game_engine::GameEngine;

// guide: flash
use bones_kernel::effects::{DrawList, Effect};
use bones_kernel::messages::gfx::DrawRect;

#[derive(Default)]
pub struct Flash {
    remaining: f32,
    duration: f32,
}

impl Effect for Flash {
    fn start(&mut self, params: &serde_json::Value) -> Result<(), String> {
        self.duration = params["duration"]
            .as_f64()
            .ok_or("flash requires a duration")? as f32;
        self.remaining = self.duration;
        Ok(())
    }

    fn tick(&mut self, dt: f32) -> bool {
        self.remaining = (self.remaining - dt).max(0.0);
        self.remaining > 0.0
    }

    fn draw(&self, out: &mut DrawList) {
        let alpha = (100.0 * self.remaining / self.duration) as u8;
        out.rectangles.push(DrawRect {
            x: 0,
            y: 0,
            w: 1 << 16,
            h: 1 << 16,
            filled: true,
            color: (255, 255, 255, alpha),
            layer: 200,
            screen_space: true,
        });
    }
}
// guide: end

fn register() -> Result<GameEngine, String> {
    // guide: register
    let engine = GameEngine::new()
        .effects()
        .effect("flash", || Box::new(Flash::default()))?;
    // guide: end
    Ok(engine)
}
