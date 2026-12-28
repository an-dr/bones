//! Built-in effects implement the same contract as game effects.

use bones_engine_messages::game_effects::{Fade, Particles};
use bones_engine_messages::gfx::DrawRect;
use serde::Deserialize;

use crate::modules::game_engine::effects::{DrawList, Effect, EffectsState};

const SCREEN: u32 = 1 << 16;
const LAYER: u8 = 200;

#[derive(Deserialize)]
struct FadeParams {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
    duration: f32,
}
#[derive(Deserialize)]
struct ParticleParams {
    x: f32,
    y: f32,
    count: u8,
    speed: f32,
    life: f32,
    size: f32,
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

fn append(state: &EffectsState, out: &mut DrawList) {
    for rect in state.rects() {
        let (x, y, w, h) = if rect.screen {
            (0, 0, SCREEN, SCREEN)
        } else {
            (
                rect.x.round() as i32,
                rect.y.round() as i32,
                rect.w.round().max(1.0) as u32,
                rect.h.round().max(1.0) as u32,
            )
        };
        out.rectangles.push(DrawRect {
            x,
            y,
            w,
            h,
            filled: true,
            color: rect.color,
            layer: LAYER,
            screen_space: rect.screen,
        });
    }
}

#[derive(Default)]
pub(crate) struct FadeEffect {
    state: EffectsState,
}
impl Effect for FadeEffect {
    fn start(&mut self, value: &serde_json::Value) -> Result<(), String> {
        let p: FadeParams =
            serde_json::from_value(value.clone()).map_err(|error| error.to_string())?;
        self.state.fade(&Fade {
            r: p.r,
            g: p.g,
            b: p.b,
            a: p.a,
            duration: p.duration,
        });
        Ok(())
    }
    fn tick(&mut self, dt: f32) -> bool {
        self.state.tick(dt);
        self.state.fade_active()
    }
    fn draw(&self, out: &mut DrawList) {
        append(&self.state, out);
    }
}

#[derive(Default)]
pub(crate) struct ParticleEffect {
    state: EffectsState,
}
impl Effect for ParticleEffect {
    fn start(&mut self, value: &serde_json::Value) -> Result<(), String> {
        let p: ParticleParams =
            serde_json::from_value(value.clone()).map_err(|error| error.to_string())?;
        self.state.burst(&Particles {
            x: p.x,
            y: p.y,
            count: p.count,
            speed: p.speed,
            life: p.life,
            size: p.size,
            r: p.r,
            g: p.g,
            b: p.b,
            a: p.a,
        });
        Ok(())
    }
    fn tick(&mut self, dt: f32) -> bool {
        self.state.tick(dt);
        self.state.particles_alive()
    }
    fn draw(&self, out: &mut DrawList) {
        append(&self.state, out);
    }
}
